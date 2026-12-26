//! Atomic publication of local generations, with one child per protocol role.
use crate::{
    bytes,
    children::{Children, agree, directory},
    protocol, random, verify,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Write,
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;
use tiny_http::{Request, Response, Server};

fn private(p: &Path) -> Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(p)?;
    let m = p.symlink_metadata()?;
    ensure!(
        m.is_dir() && m.permissions().mode() & 0o077 == 0,
        "private directory required: {}",
        p.display()
    );
    Ok(())
}

// Requests stay pending until every authenticated role reports the same digest.
struct Coordinator {
    server: Server,
    tokens: BTreeMap<u8, String>,
    phase: &'static str,
    expected: Option<String>,
    pending: BTreeMap<u8, Request>,
    started: Option<Instant>,
}
impl Coordinator {
    fn start(dir: &Path, roles: &[u8], raw: &[u8]) -> Result<Self> {
        let server = Server::http("127.0.0.1:0").map_err(|e| anyhow::anyhow!("{e}"))?;
        let port = server.server_addr().to_ip().context("missing port")?.port();
        let mut tokens = BTreeMap::new();
        for &id in roles {
            let token = random::<32>();
            fs::write(
                dir.join(format!("{id}.json")),
                serde_json::to_vec(&json!({"port":port,"token":token}))?,
            )?;
            tokens.insert(id, format!("Bearer {token}"));
        }
        Ok(Self {
            server,
            tokens,
            phase: "join",
            expected: Some(hex::encode(Sha256::digest(raw))),
            pending: BTreeMap::new(),
            started: None,
        })
    }
    fn authenticate(&self, req: &Request) -> Option<u8> {
        if req.method() != &tiny_http::Method::Post || req.body_length() != Some(64) {
            return None;
        }
        let id = req
            .url()
            .strip_prefix(&format!("/{}/", self.phase))?
            .parse::<u8>()
            .ok()?;
        let auth = req
            .headers()
            .iter()
            .find(|h| h.field.equiv("Authorization"))?
            .value
            .as_str();
        let token = self.tokens.get(&id)?;
        (bool::from(token.as_bytes().ct_eq(auth.as_bytes())) && !self.pending.contains_key(&id))
            .then_some(id)
    }
    fn poll(&mut self) -> Result<()> {
        if let Some(t) = self.started {
            ensure!(t.elapsed() < Duration::from_secs(40), "barrier timeout");
        }
        if let Some(req) = self.server.try_recv()? {
            self.arrive(req)?;
        }
        Ok(())
    }
    fn arrive(&mut self, mut req: Request) -> Result<()> {
        let Some(id) = self.authenticate(&req) else {
            req.respond(Response::empty(403))?;
            return Ok(());
        };
        let mut data = [0; 64];
        req.as_reader().read_exact(&mut data)?;
        let digest = String::from_utf8(data.to_vec())?;
        ensure!(
            data.iter().all(u8::is_ascii_hexdigit)
                && *self.expected.get_or_insert_with(|| digest.clone()) == digest,
            "roles disagree on {}",
            self.phase
        );
        self.pending.insert(id, req);
        self.started.get_or_insert_with(Instant::now);
        if self.pending.len() == self.tokens.len() {
            self.phase = if self.phase == "join" {
                "ready"
            } else {
                "done"
            };
            self.expected = None;
            self.started = None;
            for (_, request) in std::mem::take(&mut self.pending) {
                request.respond(Response::empty(204))?;
            }
        }
        Ok(())
    }
}
fn session(root: &Path, plan: &Value, manual: bool) -> Result<Value> {
    let raw = serde_json::to_vec(plan)?;
    let roles = protocol(serde_json::from_slice::<kuncipher_protocol::Plan>(&raw)?.validate())?;
    let dir = directory()?;
    let path = dir.path();
    private(&path.join("setup"))?;
    fs::write(path.join("plan.json"), &raw)?;
    let mut coordinator = Coordinator::start(path, &roles, &raw)?;
    let mut children = Children::default();
    for id in roles {
        let mut args = vec![
            "party".to_string(),
            path.display().to_string(),
            id.to_string(),
        ];
        let participant = plan["n"].as_u64().context("invalid n")? > u64::from(id);
        if participant {
            let store = root.join(format!("party-{id}"));
            let unlock = root.join("unlock");
            private(&store)?;
            private(&unlock)?;
            args.extend([
                store.display().to_string(),
                unlock.join(format!("{id}.key")).display().to_string(),
            ]);
        }
        children.spawn(path, id, &args, manual && participant)?;
    }
    let out = children.wait(false, if manual { 180 } else { 80 }, || coordinator.poll())?;
    ensure!(coordinator.phase == "done", "incomplete coordination");
    agree(out)
}

pub struct Wallet {
    pub root: PathBuf,
    pub manual: bool,
}
impl Wallet {
    pub fn run(
        &self,
        op: &str,
        config: Option<(&str, u8, u8)>,
        expected: Option<u64>,
        ids: &[u8],
        msg: &[u8],
        edgenet: bool,
    ) -> Result<Value> {
        let root = &self.root;
        private(root)?;
        let lock = File::open(root)?;
        lock.try_lock().context("wallet busy")?;
        let manifest = root.join("wallet.json");
        let mut state: Value = if op == "keygen" {
            ensure!(!manifest.try_exists()?, "wallet already exists");
            let (backend, t, n) = config.context("missing wallet settings")?;
            json!({"backend":backend,"t":t,"n":n,"epoch":0,"current":"","pk":[]})
        } else {
            serde_json::from_slice(&fs::read(&manifest)?)?
        };
        let epoch = state["epoch"].as_u64().context("missing epoch")?;
        ensure!(
            op == "keygen" || Some(epoch) == expected,
            "stale wallet epoch"
        );
        let n: u8 = serde_json::from_value(state["n"].clone())?;
        let mut ids = if op == "sign" {
            ids.to_vec()
        } else {
            (0..n).collect()
        };
        ids.sort_unstable();
        let run = random::<16>();
        let mut plan = state.clone();
        plan.as_object_mut().context("invalid manifest")?.extend(
            json!({"op":op,"run":run,"ids":ids,"msg":msg,"edgenet":edgenet})
                .as_object()
                .unwrap()
                .clone(),
        );
        let party = |id: u8| root.join(format!("party-{id}"));
        let staged = |id: u8| party(id).join(format!("{run}.share"));
        let mut published = false;
        let result = (|| {
            let result = session(root, &plan, self.manual)?;
            let pk = bytes(&result["pk"])?;
            ensure!(
                op == "keygen" || result["pk"] == state["pk"],
                "unexpected public key"
            );
            let new_epoch = epoch
                .checked_add(u64::from(op == "refresh"))
                .context("epoch overflow")?;
            ensure!(result["epoch"] == new_epoch, "unexpected epoch");
            let address = protocol(kuncipher_solana::derive(&pk))?.0;
            ensure!(bytes(&result["address"])? == address, "wrong address");
            if op == "sign" {
                verify(
                    &pk,
                    &bytes(&result["signature"])?,
                    msg,
                    if edgenet { &address } else { &[] },
                )?;
                if edgenet {
                    let packet = bytes(&result["packet"])?;
                    ensure!(
                        result["txid"] == protocol(kuncipher_solana::verify_packet(&packet))?
                            && packet.starts_with(msg)
                            && packet[166..1478] == pk,
                        "wrong packet"
                    );
                }
            } else {
                for i in 0..n {
                    ensure!(staged(i).is_file(), "missing staged share");
                }
                let old = state["current"]
                    .as_str()
                    .context("missing generation")?
                    .to_owned();
                state["current"] = json!(run);
                state["epoch"] = json!(new_epoch);
                state["pk"] = result["pk"].clone();
                let mut tmp = tempfile::NamedTempFile::new_in(root)?;
                tmp.write_all(&serde_json::to_vec(&state)?)?;
                tmp.as_file().sync_all()?;
                tmp.persist(&manifest)?;
                published = true;
                lock.sync_all()?;
                if op == "refresh" {
                    for i in 0..n {
                        if fs::remove_file(party(i).join(format!("{old}.share"))).is_err() {
                            eprintln!("Warning: retained previous share for role {i}");
                        }
                    }
                }
            }
            Ok(result)
        })();
        // Only a successful manifest rename commits staged shares. The in-memory
        // state can already name the candidate when persist() fails.
        if !published && plan["current"] != run {
            for id in ids {
                if id >= n {
                    continue;
                }
                let path = party(id);
                if !path.is_symlink() {
                    for ext in ["share", "tmp"] {
                        let _ = fs::remove_file(path.join(format!("{run}.{ext}")));
                    }
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn barrier_rejects_early_duplicate_and_disagreement() -> Result<()> {
        let tmp = directory()?;
        let mut c = Coordinator::start(tmp.path(), &[0, 1], b"plan")?;
        let request = |phase: &str, id: u8, token: &str| {
            tiny_http::TestRequest::new()
                .with_method(tiny_http::Method::Post)
                .with_path(&format!("/{phase}/{id}"))
                .with_header(tiny_http::Header::from_bytes("Authorization", token).unwrap())
                .with_body("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
                .into()
        };
        let auth = c.tokens[&0].clone();
        assert_eq!(c.authenticate(&request("ready", 0, &auth)), None);
        assert_eq!(c.authenticate(&request("join", 0, "invalid")), None);
        assert_eq!(c.authenticate(&request("join", 0, &auth)), Some(0));
        c.expected = Some("a".repeat(64));
        c.arrive(request("join", 0, &auth))?;
        assert_eq!(c.authenticate(&request("join", 0, &auth)), None);
        let other = c.tokens[&1].clone();
        c.arrive(request("join", 1, &other))?;
        assert_eq!(c.phase, "ready");
        c.arrive(request("ready", 0, &auth))?;
        let different = tiny_http::TestRequest::new()
            .with_method(tiny_http::Method::Post)
            .with_path("/ready/1")
            .with_header(tiny_http::Header::from_bytes("Authorization", other).unwrap())
            .with_body("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
        assert!(c.arrive(different.into()).is_err());
        Ok(())
    }
}
