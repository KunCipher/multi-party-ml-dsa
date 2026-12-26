//! Disposable network nodes with separate homes, real peer TLS and process restarts.
#![forbid(unsafe_code)]
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};
const KC: &str = env!("CARGO_BIN_EXE_kc");
fn cli(args: &[&str]) -> Result<String> {
    let out = Command::new(KC).arg("net").args(args).output()?;
    ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8(out.stdout)?)
}
fn sid() -> String {
    cli(&["session"]).unwrap().trim().to_owned()
}
struct Relay(Child);
impl Drop for Relay {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
struct Cluster {
    _relay: Relay,
    root: tempfile::TempDir,
    nodes: Vec<String>,
    endpoint: String,
    digest: String,
}
impl Cluster {
    fn new(t: u8, n: u8, backend: &str) -> Result<Self> {
        let mut relay = Relay(
            Command::new(KC)
                .args(["relay", "--port", "0"])
                .stdout(Stdio::piped())
                .spawn()?,
        );
        let mut buf = String::new();
        BufReader::new(relay.0.stdout.take().unwrap()).read_line(&mut buf)?;
        let endpoint = format!("127.0.0.1:{}", buf.trim().parse::<u16>()?);
        let root = tempfile::tempdir()?;
        let mut nodes = vec![];
        let mut args = vec![
            "roster".into(),
            backend.into(),
            t.to_string(),
            n.to_string(),
        ];
        for id in 0..n + if backend == "talus" { 2 } else { 0 } {
            let node = root.path().join(id.to_string()).display().to_string();
            cli(&["init", &node, &id.to_string()])?;
            args.push(format!("{node}/peer.json"));
            nodes.push(node);
        }
        let raw = cli(&args.iter().map(String::as_str).collect::<Vec<_>>())?;
        let path = root.path().join("public.json");
        fs::write(&path, &raw)?;
        let digest = hex::encode(Sha256::digest(raw.as_bytes()));
        for node in &nodes {
            cli(&["pin", node, path.to_str().unwrap(), &digest])?;
        }
        Ok(Self {
            _relay: relay,
            root,
            nodes,
            endpoint,
            digest,
        })
    }
    fn journal(&self, i: usize) -> PathBuf {
        PathBuf::from(&self.nodes[i]).join("generation.json")
    }
    fn read(&self, i: usize) -> Result<Value> {
        Ok(serde_json::from_slice(&fs::read(self.journal(i))?)?)
    }
    fn start(
        &self,
        addr: &str,
        session: &str,
        args: &str,
        roles: &[usize],
        conflict: bool,
    ) -> Result<Vec<Child>> {
        let mut jobs = vec![];
        for &i in roles {
            let mut child = Command::new(KC)
                .args(["net", "run", &self.nodes[i], addr, session])
                .args(args.split_whitespace())
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            if args.starts_with("sign") {
                child
                    .stdin
                    .take()
                    .unwrap()
                    .write_all(if i == 1 && conflict {
                        b"changed"
                    } else {
                        b"approved"
                    })?;
            }
            jobs.push(child);
        }
        Ok(jobs)
    }
    fn run(&self, session: &str, args: &str, roles: &[usize], conflict: bool) -> Result<Value> {
        let jobs = self.start(&self.endpoint, session, args, roles, conflict)?;
        let results = jobs
            .into_iter()
            .map(Child::wait_with_output)
            .collect::<std::io::Result<Vec<_>>>()?;
        ensure!(
            results.iter().all(|r| r.status.success()),
            "{}",
            results
                .iter()
                .map(|r| String::from_utf8_lossy(&r.stderr))
                .collect::<Vec<_>>()
                .join(" ")
        );
        ensure!(
            results.iter().all(|r| r.stdout == results[0].stdout),
            "roles disagree"
        );
        Ok(serde_json::from_slice(&results[0].stdout)?)
    }
    fn all(&self, session: &str, args: &str) -> Result<Value> {
        self.run(
            session,
            args,
            &(0..self.nodes.len()).collect::<Vec<_>>(),
            false,
        )
    }
}
#[test]
fn conflict_and_session_reuse() -> Result<()> {
    let c = Cluster::new(2, 2, "mithril")?;
    let pk = c.all(&sid(), "keygen")?;
    let s = sid();
    assert!(
        c.run(&s, "sign 0 0,1", &[0, 1], true)
            .unwrap_err()
            .to_string()
            .contains("peers disagree")
    );
    assert!(
        c.all(&s, "sign 0 0,1")
            .unwrap_err()
            .to_string()
            .contains("already used")
    );
    assert_eq!(c.all(&sid(), "sign 0 0,1")?["pk"], pk["pk"]);
    Ok(())
}
#[test]
fn reject_wrong_tls_identity() -> Result<()> {
    let c = Cluster::new(2, 2, "mithril")?;
    let extra = c.root.path().join("extra");
    let path = extra.to_str().unwrap();
    cli(&["init", path, "0"])?;
    let public = c.root.path().join("public.json");
    for (digest, error) in [
        ("0".repeat(64), "fingerprint mismatch"),
        (c.digest.clone(), "local identity missing"),
    ] {
        assert!(
            cli(&["pin", path, public.to_str().unwrap(), &digest])
                .unwrap_err()
                .to_string()
                .contains(error)
        );
    }
    fs::write(
        format!("{}/tls.key", c.nodes[0]),
        fs::read(extra.join("tls.key"))?,
    )?;
    assert!(c.all(&sid(), "keygen").is_err());
    assert!(!c.journal(0).exists() && !c.journal(1).exists());
    Ok(())
}
#[test]
fn refresh_and_stale_epoch() -> Result<()> {
    for (t, n, first, last) in [(2, 3, "0,1", "1,2"), (3, 5, "0,1,2", "2,3,4")] {
        let c = Cluster::new(t, n, "talus")?;
        let wallet = c.all(&sid(), "keygen")?;
        let a = (0..t as usize)
            .chain(n as usize..c.nodes.len())
            .collect::<Vec<_>>();
        let b = ((n - t) as usize..c.nodes.len()).collect::<Vec<_>>();
        let sign = |epoch, ids, roles: &[usize]| {
            c.run(&sid(), &format!("sign {epoch} {ids}"), roles, false)
        };
        for result in [
            sign(0, first, &a)?,
            c.all(&sid(), "refresh 0")?,
            sign(1, last, &b)?,
        ] {
            for key in ["pk", "address"] {
                assert_eq!(result[key], wallet[key]);
            }
        }
        assert!(
            sign(0, first, &a)
                .unwrap_err()
                .to_string()
                .contains("stale epoch")
        );
        for node in &c.nodes[n as usize..] {
            for name in ["shares", "unlock.key"] {
                assert!(!PathBuf::from(node).join(name).exists());
            }
        }
    }
    Ok(())
}
#[test]
fn interrupted_handshake() -> Result<()> {
    let c = Cluster::new(2, 2, "mithril")?;
    let s = sid();
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let jobs = c.start(
        &listener.local_addr()?.to_string(),
        &s,
        "keygen",
        &[0, 1],
        false,
    )?;
    let peers = [listener.accept()?.0, listener.accept()?.0];
    for mut peer in peers {
        peer.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut header = [0; 33];
        peer.read_exact(&mut header)?;
        if header[32] == 1 {
            let mut tls = [0; 1];
            peer.read_exact(&mut tls)?;
            assert_eq!(tls, [0x16]);
        }
    }
    for child in jobs {
        assert!(!child.wait_with_output()?.status.success());
    }
    assert_eq!(
        c.all(&s, "recover")?,
        json!({"committed":false,"active":null})
    );
    assert_eq!(c.all(&sid(), "keygen")?["epoch"], 0);
    Ok(())
}
#[test]
fn resume_staged_decision() -> Result<()> {
    let c = Cluster::new(2, 3, "talus")?;
    let s = sid();
    let original = c.all(&s, "keygen")?;
    let mut j = c.read(0)?;
    j["pending"] = j["active"].take();
    fs::write(c.journal(0), serde_json::to_vec(&j)?)?;
    assert!(
        cli(&["run", &c.nodes[0], &c.endpoint, &sid(), "refresh", "0"])
            .unwrap_err()
            .to_string()
            .contains("unresolved generation")
    );
    let decision = c.all(&s, "recover")?;
    assert_eq!(decision["committed"], true);
    assert_eq!(decision, c.all(&s, "recover")?);
    assert_eq!(
        original["pk"],
        c.run(&sid(), "sign 0 0,2", &[0, 2, 3, 4], false)?["pk"]
    );
    Ok(())
}
#[test]
fn recover_incomplete_refresh() -> Result<()> {
    let c = Cluster::new(2, 3, "talus")?;
    let original = c.all(&sid(), "keygen")?;
    let s = sid();
    let addr = TcpListener::bind("127.0.0.1:0")?.local_addr()?.to_string();
    assert!(cli(&["run", &c.nodes[0], &addr, &s, "refresh", "0"]).is_err());
    assert!(
        PathBuf::from(&c.nodes[0])
            .join(format!("{s}.used"))
            .exists()
    );
    let mut j = c.read(3)?;
    j["pending"] = j["active"].clone();
    j["pending"]["current"] = json!(s);
    j["pending"]["epoch"] = json!(1);
    fs::write(c.journal(3), serde_json::to_vec(&j)?)?;
    assert_eq!(c.all(&s, "recover")?["committed"], false);
    assert!(c.read(3)?["pending"].is_null());
    assert_eq!(
        original["pk"],
        c.run(&sid(), "sign 0 0,1", &[0, 1, 3, 4], false)?["pk"]
    );
    assert_eq!(c.all(&sid(), "refresh 0")?["epoch"], 1);
    Ok(())
}
