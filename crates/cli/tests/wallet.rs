//! Real processes and disposable private directories only.
#![forbid(unsafe_code)]
use anyhow::{Result, ensure};
use serde_json::Value;
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Stdio},
};

const KC: &str = env!("CARGO_BIN_EXE_kc");
fn temp() -> Result<tempfile::TempDir> {
    Ok(tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")?)
}
fn wallet(dir: &Path, args: &str, msg: &[u8]) -> Result<Value> {
    let mut child = Command::new(KC)
        .arg("wallet")
        .arg("--root")
        .arg(dir)
        .args(args.split_whitespace())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child.stdin.take().unwrap().write_all(msg)?;
    let out = child.wait_with_output()?;
    ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(serde_json::from_slice(&out.stdout)?)
}
fn shares(dir: &Path, n: u8) -> Result<Vec<std::path::PathBuf>> {
    let m: Value = serde_json::from_slice(&fs::read(dir.join("wallet.json"))?)?;
    let id = m["current"].as_str().unwrap();
    Ok((0..n)
        .map(|i| dir.join(format!("party-{i}/{id}.share")))
        .collect())
}
#[test]
fn fresh_groups_and_invalid_rosters() -> Result<()> {
    for n in 2..=6 {
        for t in 2..=n {
            let ids = (n - t..n)
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let out = Command::new(KC)
                .args(["ceremony", "--n", &n.to_string(), "--active", &ids])
                .output()?;
            ensure!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
    for bad in ["1", "1,1", "1,3"] {
        assert!(
            !Command::new(KC)
                .args(["ceremony", "--n", "3", "--active", bad])
                .output()?
                .status
                .success()
        );
    }
    Ok(())
}
#[test]
fn participants_reject_conflicting_messages() -> Result<()> {
    let dir = temp()?;
    let mut jobs = vec![];
    for id in 0..3 {
        let mut child = Command::new(KC)
            .arg("oneshot")
            .arg(dir.path())
            .args([&id.to_string(), "3", "0,2", "--announce"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        child.stdin.take().unwrap().write_all(if id == 2 {
            b"amount=2000"
        } else {
            b"amount=1000"
        })?;
        jobs.push(child);
    }
    for (id, job) in jobs.into_iter().enumerate() {
        let result = job.wait_with_output()?;
        if id != 1 {
            assert!(!result.status.success());
            assert!(String::from_utf8_lossy(&result.stderr).contains("peers disagree"));
        }
    }
    Ok(())
}
#[test]
fn ledger_prevents_reuse() -> Result<()> {
    for (n, ids) in [("2", "0,1"), ("3", "0,2"), ("5", "0,2,4")] {
        let out = Command::new(KC)
            .args(["ledger", "--n", n, "--active", ids])
            .output()?;
        assert!(out.status.success());
        let payment: Value = serde_json::from_slice(&out.stdout)?;
        assert_eq!(payment["amount"], 100);
        assert_eq!(payment["owner"].as_str().unwrap().len(), 64);
    }
    Ok(())
}
#[test]
fn mithril_restart() -> Result<()> {
    let dir = temp()?;
    let op = |args: &str| wallet(dir.path(), args, b"message\0\xff");
    let original = op("keygen --backend mithril")?;
    let paths = shares(dir.path(), 3)?;
    let before = paths
        .iter()
        .map(fs::read)
        .collect::<std::io::Result<Vec<_>>>()?;
    assert_eq!(op("sign --active 0,2 --epoch 0")?["pk"], original["pk"]);
    for (i, path) in paths.iter().enumerate() {
        assert_eq!(before[i] == fs::read(path)?, i == 1);
    }
    op("sign --active 1,2 --epoch 0")?;
    assert!(
        op("refresh --epoch 0")
            .unwrap_err()
            .to_string()
            .contains("Mithril")
    );
    assert!(op("keygen").is_err());
    Ok(())
}
#[test]
fn staged_refresh_and_new_subset() -> Result<()> {
    let dir = temp()?;
    let root = dir.path();
    let op = |args: &str| wallet(root, args, b"test");
    let initial = op("keygen")?;
    let old = shares(root, 3)?;
    op("sign --active 0,1 --epoch 0")?;
    // Pause a manual round and force publication to fail after all roles succeed.
    let mut parent = Command::new(KC)
        .arg("wallet")
        .arg("--root")
        .arg(root)
        .args(["--manual", "refresh", "--epoch", "0"])
        .stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut lines = BufReader::new(parent.stderr.take().unwrap()).lines();
    let commands = lines
        .by_ref()
        .take(3)
        .collect::<std::io::Result<Vec<_>>>()?;
    let manifest = root.join("wallet.json");
    let saved = root.join("saved.json");
    fs::rename(&manifest, &saved)?;
    fs::create_dir(&manifest)?;
    let mut jobs = vec![];
    for line in commands {
        let parts: Vec<_> = line.split('\'').skip(1).step_by(2).collect();
        assert_eq!(parts[0], KC);
        assert_eq!(parts[1], "party");
        jobs.push(
            Command::new(KC)
                .args(&parts[1..6])
                .stdout(fs::File::create_new(parts[6])?)
                .spawn()?,
        );
    }
    for mut job in jobs {
        assert!(job.wait()?.success());
    }
    assert!(!parent.wait()?.success());
    fs::remove_dir(&manifest)?;
    fs::rename(saved, manifest)?;
    for path in &old {
        assert!(path.is_file());
        assert_eq!(
            fs::read_dir(path.parent().unwrap())?
                .flatten()
                .filter(|e| e.path().extension().is_some_and(|s| s == "share"))
                .count(),
            1
        );
    }
    op("sign --active 0,2 --epoch 0")?;
    assert_eq!(op("refresh --epoch 0")?["pk"], initial["pk"]);
    assert!(old.iter().all(|p| !p.exists()));
    for args in ["sign --active 0,1 --epoch 0", "refresh --epoch 0"] {
        assert!(op(args).unwrap_err().to_string().contains("stale"));
    }
    let sender = bs58::decode(initial["address"].as_str().unwrap())
        .into_vec()?
        .try_into()
        .unwrap();
    let msg = kuncipher_solana::message(&sender, &[7; 32], 1_000_000, &[9; 32]).unwrap();
    let signed = wallet(root, "sign --active 1,2 --epoch 1 --edgenet", &msg)?;
    assert_eq!(signed["address"], initial["address"]);
    assert_eq!(hex::decode(signed["packet"].as_str().unwrap())?.len(), 3898);
    assert_eq!(op("refresh --epoch 1")?["epoch"], 2);
    Ok(())
}
#[test]
fn tampered_share_fails_closed() -> Result<()> {
    let root = temp()?;
    let op = |args: &str| wallet(root.path(), args, b"ok");
    op("keygen --n 2")?;
    let path = shares(root.path(), 2)?[0].clone();
    let original = fs::read(&path)?;
    assert_eq!(path.metadata()?.permissions().mode() & 0o077, 0);
    let mut bad = original.clone();
    *bad.last_mut().unwrap() ^= 1;
    fs::write(&path, bad)?;
    assert!(op("refresh --epoch 0").is_err());
    assert_eq!(shares(root.path(), 2)?[0], path);
    fs::write(path, original)?;
    op("sign --active 0,1 --epoch 0")?;
    Ok(())
}
#[test]
fn three_of_five() -> Result<()> {
    let root = temp()?;
    let op = |args: &str| wallet(root.path(), args, b"three");
    let first = op("keygen --t 3 --n 5")?;
    op("refresh --epoch 0")?;
    assert_eq!(op("sign --epoch 1 --active 0,2,4")?["pk"], first["pk"]);
    for ids in ["0,2", "0,0,1", "0,2,5"] {
        assert!(op(&format!("sign --epoch 1 --active {ids}")).is_err());
    }
    Ok(())
}
#[test]
fn offline_drivers() -> Result<()> {
    for driver in ["mithril", "rotation", "multiprocess", "network"] {
        let tmp = temp()?;
        let receipt = tmp.path().join("receipt.json");
        let out = Command::new(KC)
            .args(["solana", "--driver", driver, "--receipt"])
            .arg(&receipt)
            .output()?;
        ensure!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            Command::new(KC)
                .args(["solana", "--verify"])
                .arg(&receipt)
                .output()?
                .status
                .success()
        );
        assert!(
            !Command::new(KC)
                .args(["solana", "--receipt"])
                .arg(&receipt)
                .output()?
                .status
                .success()
        );
    }
    Ok(())
}
