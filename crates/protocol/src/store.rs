//! A single local party's store. Only encrypted records are written. The
//! demo places a separate unlock file outside the participant directory.
use super::{Plan, Result};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce, aead::AeadInPlace};
use rand_core::{OsRng, RngCore};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;

pub(crate) fn check(path: &Path, dir: bool) -> Result<()> {
    let m = fs::symlink_metadata(path)?;
    if m.permissions().mode() & 0o077 != 0 || if dir { !m.is_dir() } else { !m.is_file() } {
        return Err("expected private file or directory".into());
    }
    Ok(())
}
pub(crate) fn create(path: &Path, data: &[u8]) -> Result<()> {
    let mut f = OpenOptions::new()
        .mode(0o600)
        .create_new(true)
        .write(true)
        .open(path)?;
    f.write_all(data)?;
    f.sync_all()?;
    File::open(path.parent().unwrap())?.sync_all()?;
    Ok(())
}

pub struct Store {
    dir: PathBuf,
    me: u8,
    cipher: XChaCha20Poly1305,
    _lock: File,
}
impl Store {
    pub fn open(dir: &Path, unlock: &Path, me: u8, create_key: bool) -> Result<Self> {
        check(dir, true)?;
        check(unlock.parent().ok_or("no unlock directory")?, true)?;
        let lock = File::open(dir)?;
        lock.try_lock()?;
        if create_key && !unlock.exists() {
            let mut key = Zeroizing::new([0u8; 32]);
            OsRng.fill_bytes(&mut *key);
            create(unlock, key.as_slice())?;
        }
        check(unlock, false)?;
        let key = Zeroizing::new(fs::read(unlock)?);
        let cipher = XChaCha20Poly1305::new_from_slice(&key).map_err(|_| "invalid unlock key")?;
        Ok(Self {
            dir: dir.into(),
            me,
            cipher,
            _lock: lock,
        })
    }

    fn binding(&self, p: &Plan, pk: &[u8], generation: &str, epoch: u64) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(&(
            "kc/store/v1",
            p.backend,
            p.t,
            p.n,
            self.me,
            pk,
            generation,
            epoch,
        ))?)
    }

    pub fn load(&self, p: &Plan) -> Result<(u64, Zeroizing<Vec<u8>>)> {
        let path = self.dir.join(format!("{}.share", p.current));
        check(&path, false)?;
        let mut bytes = Zeroizing::new(fs::read(path)?);
        if !(48..=65536).contains(&bytes.len()) {
            return Err("invalid sealed length".into());
        }
        let nonce = XNonce::clone_from_slice(&bytes[..24]);
        bytes.drain(..24);
        let aad = self.binding(p, &p.pk, &p.current, p.epoch)?;
        self.cipher
            .decrypt_in_place(&nonce, &aad, &mut *bytes)
            .map_err(|_| "share authentication failed")?;
        let counter = u64::from_be_bytes(bytes[..8].try_into()?);
        bytes.drain(..8);
        Ok((counter, bytes))
    }

    // New generations are immutable until the public pointer is switched.
    // For Mithril reserve the entire retry budget *before* emitting round one.
    pub fn save(&self, p: &Plan, pk: &[u8], key: &[u8], counter: u64) -> Result<()> {
        let (generation, epoch) = if p.op == super::Op::Sign {
            (&p.current, p.epoch)
        } else {
            (&p.run, p.output_epoch()?)
        };
        let path = self.dir.join(format!("{generation}.share"));
        let tmp = self.dir.join(format!("{}.tmp", p.run));
        let aad = self.binding(p, pk, generation, epoch)?;
        let mut nonce = [0u8; 24];
        OsRng.fill_bytes(&mut nonce);
        let mut buf = Zeroizing::new(Vec::with_capacity(key.len() + 24));
        buf.extend(counter.to_be_bytes());
        buf.extend(key);
        self.cipher
            .encrypt_in_place(XNonce::from_slice(&nonce), &aad, &mut *buf)
            .map_err(|_| "cannot seal share")?;
        let mut record = nonce.to_vec();
        record.extend_from_slice(&buf);
        create(&tmp, &record)?;
        if p.op == super::Op::Sign {
            fs::rename(&tmp, path)?;
        } else {
            fs::hard_link(&tmp, path)?;
            fs::remove_file(&tmp)?;
        }
        File::open(&self.dir)?.sync_all()?;
        Ok(())
    }
}
