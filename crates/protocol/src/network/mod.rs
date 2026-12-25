//! Separate role directories, authenticated peer links and local generation journals.
mod channel;
mod transaction;

use super::{Backend, Op, Plan, Result, store};
use rand_core::{OsRng, RngCore};
use rcgen::{CertificateParams, KeyPair, PKCS_ML_DSA_44};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Peer {
    id: u8,
    cert: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Roster {
    backend: Backend,
    t: u8,
    n: u8,
    peers: Vec<Peer>,
}

struct Node {
    home: PathBuf,
    id: u8,
    roster: Roster,
    group: [u8; 32],
    key: Zeroizing<Vec<u8>>,
}

fn token() -> String {
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    format!("{:032x}", u128::from_be_bytes(bytes))
}

fn init(home: &Path, id: u8) -> Result<()> {
    if id > 7 {
        return Err("invalid role".into());
    }
    fs::DirBuilder::new().mode(0o700).create(home)?;
    let key = KeyPair::generate_for(&PKCS_ML_DSA_44)?;
    let mut params = CertificateParams::new(vec![format!("role-{id}.kuncipher.invalid")])?;
    params.distinguished_name = rcgen::DistinguishedName::new();
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, format!("KunCipher role {id}"));
    let cert = params.self_signed(&key)?;
    let public = serde_json::to_string(&Peer {
        id,
        cert: cert.der().to_vec(),
    })?;
    store::create(&home.join("tls.key"), &Zeroizing::new(key.serialize_der()))?;
    store::create(&home.join("peer.json"), public.as_bytes())?;
    println!("{public}");
    Ok(())
}

impl Roster {
    fn validate(&self) -> Result<()> {
        let plan = Plan {
            backend: self.backend,
            t: self.t,
            n: self.n,
            run: "0".repeat(32),
            op: Op::Keygen,
            current: String::new(),
            epoch: 0,
            pk: vec![],
            ids: (0..self.n).collect(),
            msg: vec![],
            edgenet: false,
        };
        let roles = plan.validate()?;
        if roles.len() != self.peers.len() {
            return Err("wrong number of network roles".into());
        }
        for (id, p) in roles.into_iter().zip(&self.peers) {
            if p.id != id
                || p.cert.is_empty()
                || p.cert.len() > 16384
                || self.peers[..id as usize]
                    .iter()
                    .any(|other| other.cert == p.cert)
            {
                return Err("invalid, repeated or out-of-order identity".into());
            }
        }
        Ok(())
    }
}

fn roster(args: &[String]) -> Result<()> {
    let mut peers = Vec::new();
    for path in &args[3..] {
        peers.push(serde_json::from_slice::<Peer>(&fs::read(path)?)?);
    }
    peers.sort_by_key(|p| p.id);
    let roster = Roster {
        backend: serde_json::from_value(args[0].clone().into())?,
        t: args[1].parse()?,
        n: args[2].parse()?,
        peers,
    };
    roster.validate()?;
    let raw = format!("{}\n", serde_json::to_string(&roster)?);
    eprintln!("Roster SHA-256  {:x}", Sha256::digest(raw.as_bytes()));
    print!("{raw}");
    Ok(())
}

fn read_roster(home: &Path, raw: &[u8]) -> Result<(u8, Roster)> {
    store::check(home, true)?;
    let peer: Peer = serde_json::from_slice(&fs::read(home.join("peer.json"))?)?;
    let roster: Roster = serde_json::from_slice(raw)?;
    roster.validate()?;
    if roster.peers.get(peer.id as usize).map(|p| &p.cert) != Some(&peer.cert) {
        return Err("local identity missing from roster".into());
    }
    Ok((peer.id, roster))
}

impl Node {
    fn open(home: &Path) -> Result<Self> {
        let file = home.join("roster.json");
        store::check(&file, false)?;
        let raw = fs::read(file)?;
        let (id, roster) = read_roster(home, &raw)?;
        let key = home.join("tls.key");
        store::check(&key, false)?;
        Ok(Self {
            home: home.into(),
            id,
            roster,
            group: Sha256::digest(raw).into(),
            key: Zeroizing::new(fs::read(key)?),
        })
    }
}

/// Outbound-only command line. A node always chooses the local operation
/// and transaction, never signing a job supplied by the relay.
pub fn cli(a: &[String]) -> Result<()> {
    match a.first().map(String::as_str) {
        Some("init") if a.len() == 3 => init(Path::new(&a[1]), a[2].parse()?),
        Some("roster") if a.len() >= 6 => roster(&a[1..]),
        Some("pin") if a.len() == 4 => {
            let raw = fs::read(&a[2])?;
            if format!("{:x}", Sha256::digest(&raw)) != a[3] {
                return Err("roster fingerprint mismatch".into());
            }
            let home = Path::new(&a[1]);
            read_roster(home, &raw)?;
            store::create(&home.join("roster.json"), &raw)
        }
        Some("session") if a.len() == 1 => {
            println!("{}", token());
            Ok(())
        }
        Some("run") if a.len() >= 5 => {
            if !super::valid_id(&a[3]) || a[3] != a[3].to_ascii_lowercase() {
                return Err("invalid session".into());
            }
            let node = Node::open(Path::new(&a[1]))?;
            let mut msg = Vec::new();
            if matches!(a[4].as_str(), "sign" | "edgenet") {
                std::io::stdin().take(65537).read_to_end(&mut msg)?;
            }
            let out = node.execute(a[2].parse()?, &a[3], &a[4..], msg)?;
            println!("{out}");
            Ok(())
        }
        _ => Err(concat!(
            "net init DIR ID | roster BACKEND T N PEERS... | pin DIR ROSTER SHA256 | session | ",
            "run DIR RELAY SESSION keygen|refresh EPOCH|sign EPOCH IDS|edgenet EPOCH IDS|recover"
        )
        .into()),
    }
}
