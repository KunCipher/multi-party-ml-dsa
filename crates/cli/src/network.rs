//! Bounded relay and a disposable cluster of independently pinned TLS nodes.
use crate::{
    bytes,
    children::{Children, agree, directory},
    random, verify,
};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env, fs,
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    sync::Arc,
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::{Mutex, Semaphore, oneshot},
    time::timeout,
};

type Waiting = Arc<
    Mutex<
        HashMap<
            [u8; 32],
            (
                u8,
                oneshot::Sender<(TcpStream, tokio::sync::OwnedSemaphorePermit)>,
            ),
        >,
    >,
>;
async fn forward(
    mut r: tokio::net::tcp::ReadHalf<'_>,
    mut w: tokio::net::tcp::WriteHalf<'_>,
) -> Result<()> {
    let mut buf = vec![0; 65536];
    loop {
        let n = timeout(Duration::from_secs(60), r.read(&mut buf)).await??;
        if n == 0 {
            w.shutdown().await?;
            return Ok(());
        }
        timeout(Duration::from_secs(15), w.write_all(&buf[..n])).await??;
    }
}
async fn pair(
    mut socket: TcpStream,
    map: Waiting,
    permit: tokio::sync::OwnedSemaphorePermit,
) -> Result<()> {
    let mut hello = [0; 33];
    timeout(Duration::from_secs(5), socket.read_exact(&mut hello)).await??;
    let token: [u8; 32] = hello[..32].try_into()?;
    let side = hello[32];
    ensure!(side <= 1, "unknown side");
    let receiver = {
        let mut entries = map.lock().await;
        if let Some((waiting, _)) = entries.get(&token) {
            ensure!(side != *waiting, "duplicate route");
            let (_, sender) = entries.remove(&token).unwrap();
            let _ = sender.send((socket, permit));
            return Ok(());
        }
        let (sender, receiver) = oneshot::channel();
        entries.insert(token, (side, sender));
        receiver
    };
    let (mut peer, _peer_permit) = match timeout(Duration::from_secs(45), receiver).await {
        Ok(result) => result?,
        Err(_) => {
            let mut entries = map.lock().await;
            if entries.get(&token).is_some_and(|(_, tx)| tx.is_closed()) {
                entries.remove(&token);
            }
            return Ok(());
        }
    };
    let (a, b) = socket.split();
    let (c, d) = peer.split();
    timeout(Duration::from_secs(600), async {
        tokio::try_join!(forward(a, d), forward(c, b))
    })
    .await??;
    drop(permit);
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
pub async fn relay(host: String, port: u16) -> Result<()> {
    let listener = TcpListener::bind((host, port)).await?;
    println!("{}", listener.local_addr()?.port());
    let map = Waiting::default();
    let permits = Arc::new(Semaphore::new(256));
    loop {
        let (socket, _) = listener.accept().await?;
        if let Ok(permit) = permits.clone().try_acquire_owned() {
            let map = map.clone();
            tokio::spawn(async move {
                let _ = pair(socket, map, permit).await;
            });
        }
    }
}

pub struct Cluster {
    _relay: Children,
    _root: tempfile::TempDir,
    nodes: Vec<String>,
    addr: String,
    n: u8,
}
fn command(args: &[String]) -> Result<Vec<u8>> {
    let out = Command::new(env::current_exe()?)
        .env_clear()
        .arg("net")
        .args(args)
        .output()?;
    ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(out.stdout)
}
impl Cluster {
    pub fn new(backend: &str, t: u8, n: u8) -> Result<Self> {
        ensure!(
            (2..=6).contains(&n) && (2..=n).contains(&t),
            "invalid threshold"
        );
        let mut relay = Children::default();
        relay.jobs.push(
            Command::new(env::current_exe()?)
                .env_clear()
                .args(["relay", "--port", "0"])
                .stdout(Stdio::piped())
                .spawn()?,
        );
        let mut line = String::new();
        BufReader::new(relay.jobs[0].stdout.take().context("relay stdout")?)
            .read_line(&mut line)?;
        let addr = format!("127.0.0.1:{}", line.trim().parse::<u16>()?);
        let dir = directory()?;
        let mut nodes = Vec::new();
        let mut args = vec![
            "roster".into(),
            backend.into(),
            t.to_string(),
            n.to_string(),
        ];
        for i in 0..n + if backend == "talus" { 2 } else { 0 } {
            let node = dir.path().join(format!("node-{i}")).display().to_string();
            command(&["init".into(), node.clone(), i.to_string()])?;
            args.push(format!("{node}/peer.json"));
            nodes.push(node);
        }
        let raw = command(&args)?;
        let fingerprint = hex::encode(Sha256::digest(&raw));
        for node in &nodes {
            let path = format!("{node}/public.json");
            fs::write(&path, &raw)?;
            command(&["pin".into(), node.clone(), path, fingerprint.clone()])?;
        }
        Ok(Self {
            _relay: relay,
            _root: dir,
            nodes,
            addr,
            n,
        })
    }
    pub fn run(&self, op: &str, epoch: u64, ids: &[u8], msg: &[u8]) -> Result<Value> {
        let dir = directory()?;
        let sid = random::<16>();
        let mut group = Children::default();
        let signing = matches!(op, "sign" | "edgenet");
        for (i, node) in self.nodes.iter().enumerate() {
            let role = i as u8;
            if signing && role < self.n && !ids.contains(&role) {
                continue;
            }
            let mut args = vec![
                "net".into(),
                "run".into(),
                node.clone(),
                self.addr.clone(),
                sid.clone(),
                op.into(),
            ];
            if op == "refresh" || signing {
                args.push(epoch.to_string());
            }
            if signing {
                args.push(crate::csv(ids));
            }
            group.spawn(dir.path(), role, &args, false)?;
            group.send(group.jobs.len() - 1, msg)?;
        }
        let out = agree(group.wait(false, 80, || Ok(()))?)?;
        if signing {
            let ctx = if op == "edgenet" {
                bytes(&out["address"])?
            } else {
                vec![]
            };
            verify(&bytes(&out["pk"])?, &bytes(&out["signature"])?, msg, &ctx)?;
        }
        Ok(out)
    }
}
