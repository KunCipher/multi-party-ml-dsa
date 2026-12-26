//! Each role runs in a separate process. A session owns and reaps every child.
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Children {
    pub jobs: Vec<Child>,
    outputs: Vec<PathBuf>,
}

impl Drop for Children {
    fn drop(&mut self) {
        for job in &mut self.jobs {
            let _ = job.kill();
            let _ = job.wait();
        }
    }
}
impl Children {
    pub fn spawn(&mut self, dir: &Path, id: u8, args: &[String], manual: bool) -> Result<()> {
        let out = dir.join(format!("{id}.out"));
        self.outputs.push(out.clone());
        let exe = env::current_exe()?;
        if manual {
            let escape = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
            eprintln!(
                "{} {} > {}",
                escape(exe.to_str().context("non-UTF-8 path")?),
                args.iter().map(|s| escape(s)).collect::<Vec<_>>().join(" "),
                escape(out.to_str().context("non-UTF-8 path")?)
            );
            return Ok(());
        }
        self.jobs.push(
            Command::new(exe)
                .env_clear()
                .args(args)
                .stdin(Stdio::piped())
                .stdout(fs::File::create_new(out)?)
                .spawn()?,
        );
        Ok(())
    }
    pub fn send(&mut self, index: usize, message: &[u8]) -> Result<()> {
        self.jobs[index]
            .stdin
            .take()
            .context("missing child stdin")?
            .write_all(message)?;
        Ok(())
    }
    pub fn wait(
        &mut self,
        announcement: bool,
        seconds: u64,
        mut poll: impl FnMut() -> Result<()>,
    ) -> Result<Vec<Value>> {
        let deadline = Instant::now() + Duration::from_secs(seconds);
        loop {
            poll()?;
            let mut done = true;
            for child in &mut self.jobs {
                match child.try_wait()? {
                    Some(s) if !s.success() => bail!("role aborted ({s})"),
                    None => done = false,
                    _ => {}
                }
            }
            if done || announcement {
                let mut results = Vec::new();
                for p in &self.outputs {
                    if !p.exists() {
                        break;
                    }
                    let bytes = fs::read(p)?;
                    if !bytes.ends_with(b"\n") {
                        break;
                    }
                    let row = bytes
                        .split(|b| *b == b'\n')
                        .rfind(|v| !v.is_empty())
                        .context("empty result")?;
                    results.push(serde_json::from_slice(row)?);
                }
                if results.len() == self.outputs.len() {
                    return Ok(results);
                }
                ensure!(
                    !done || self.jobs.len() != self.outputs.len(),
                    "missing participant output"
                );
            }
            ensure!(Instant::now() < deadline, "session timeout");
            thread::sleep(Duration::from_millis(5));
        }
    }
}
pub fn agree(mut results: Vec<Value>) -> Result<Value> {
    let first = results.pop().context("no participants")?;
    ensure!(results.iter().all(|v| *v == first), "roles disagree");
    Ok(first)
}
pub fn directory() -> Result<tempfile::TempDir> {
    use std::os::unix::fs::PermissionsExt;
    Ok(tempfile::Builder::new()
        .prefix("kc-")
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")?)
}
