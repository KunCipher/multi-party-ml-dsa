//! Prepare patched dependencies without loading the parent Cargo workspace.
#![forbid(unsafe_code)]
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Read},
    os::unix::fs::symlink,
    path::{Component, Path, PathBuf},
    process::Command,
};

const PACKAGES: [(&str, &str, &str); 2] = [
    (
        "threshold-ml-dsa",
        "0.5.1",
        "42ce67c2c040e41727eb17b72e7324e11b0cf9001f23a3cbc148f9633ebe3c2b",
    ),
    (
        "confium-tc-ml-dsa",
        "0.10.22",
        "d9384ebe080f40addc6ce943466e038963240a846a18deb71e7ed59f565af534",
    ),
];
fn archive(
    cache: &Path,
    home: &Path,
    name: &str,
    package: &str,
    hash: &str,
    offline: bool,
) -> Result<Vec<u8>> {
    let filename = format!("{package}.crate");
    let path = cache.join(&filename);
    let candidates = fs::read_dir(home.join("registry/cache"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path().join(&filename));
    let valid = |data: &[u8]| format!("{:x}", Sha256::digest(data)) == hash;
    for p in std::iter::once(path.clone()).chain(candidates) {
        if let Ok(bytes) = fs::read(p)
            && valid(&bytes)
        {
            return Ok(bytes);
        }
    }
    ensure!(
        !offline,
        "Missing verified archive for {filename} in offline mode"
    );
    let mut bytes = Vec::new();
    ureq::get(&format!(
        "https://static.crates.io/crates/{name}/{filename}"
    ))
    .timeout(std::time::Duration::from_secs(90))
    .call()?
    .into_reader()
    .take(32 << 20)
    .read_to_end(&mut bytes)?;
    ensure!(valid(&bytes), "Checksum mismatch for {package}");
    let mut tmp = tempfile::NamedTempFile::new_in(cache)?;
    io::copy(&mut &bytes[..], &mut tmp)?;
    tmp.persist(path)?;
    Ok(bytes)
}
fn unpack(data: &[u8], package: &str, root: &Path) -> Result<()> {
    for entry in tar::Archive::new(flate2::read::GzDecoder::new(data)).entries()? {
        let mut entry = entry?;
        if entry.header().entry_type().is_dir() {
            continue;
        }
        let path = entry.path()?;
        let rel = path.strip_prefix(package)?;
        ensure!(
            entry.header().entry_type().is_file()
                && rel.components().all(|c| matches!(c, Component::Normal(_))),
            "Unsafe archive entry"
        );
        let dest = root.join(rel);
        fs::create_dir_all(dest.parent().context("No parent")?)?;
        io::copy(&mut entry, &mut fs::File::create_new(dest)?)?;
    }
    Ok(())
}
fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    ensure!(
        args.is_empty() || args == ["--offline"],
        "usage: kc-prepare [--offline]"
    );
    let offline = !args.is_empty() || env::var("CARGO_NET_OFFLINE").as_deref() == Ok("true");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let home = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".cargo")))
        .context("Missing Cargo home")?
        .canonicalize()?;
    ensure!(
        !home.starts_with(&root),
        "Set CARGO_HOME outside the checkout"
    );
    let cache = home.join("kuncipher/multi-party-ml-dsa");
    fs::create_dir_all(&cache)?;
    let patches = root.join("patches");
    let mut digest = Sha256::new();
    digest.update(include_bytes!("main.rs"));
    let mut paths = fs::read_dir(&patches)?
        .map(|e| e.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.sort();
    for path in paths {
        if matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("rs" | "patch")
        ) {
            digest.update(path.file_name().unwrap().as_encoded_bytes());
            digest.update(fs::read(path)?);
        }
    }
    let dest = cache.join(format!("{:x}", digest.finalize()));
    if !dest.is_dir() {
        let stage = tempfile::tempdir_in(&cache)?;
        for (name, version, hash) in PACKAGES {
            let package = format!("{name}-{version}");
            let bytes = archive(&cache, &home, name, &package, hash, offline)?;
            let source = stage.path().join(name);
            unpack(&bytes, &package, &source)?;
            let status = Command::new("git")
                .args(["apply", "--unidiff-zero"])
                .arg(patches.join(format!("{package}.patch")))
                .current_dir(&source)
                .status()?;
            ensure!(status.success(), "Patch failed for {package}");
            if name == "confium-tc-ml-dsa" {
                fs::create_dir_all(source.join("src/talus"))?;
                fs::copy(patches.join("ipc.rs"), source.join("src/talus/ipc.rs"))?;
            }
        }
        if let Err(e) = fs::rename(stage.path(), &dest)
            && !dest.is_dir()
        {
            return Err(e.into());
        }
    }
    let link = root.join(".deps");
    if link.read_link().ok().as_ref() != Some(&dest) {
        ensure!(
            link.is_symlink() || !link.try_exists()?,
            "Refusing to replace .deps"
        );
        let tmp = tempfile::tempdir_in(&root)?;
        let pending = tmp.path().join("deps");
        symlink(&dest, &pending)?;
        fs::rename(pending, link)?;
    }
    println!("Prepared dependencies in {}", dest.display());
    Ok(())
}
