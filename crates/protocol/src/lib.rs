//! Threshold research runner with separate local and network transports.
#![forbid(unsafe_code)]
pub use kuncipher_transport as mesh;
pub mod mithril;
pub mod network;
pub use kuncipher_solana as solana;
mod store;
mod talus;
use confium_tc_ml_dsa::talus::TalusKeyShare;
use mesh::Mesh;
use multi_party_ml_dsa::threshold::Participant;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, time::Duration};
use store::Store;
use threshold_ml_dsa::rss::ThresholdPrivateKey;
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Serialize, Deserialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Op {
    Keygen,
    Sign,
    Refresh,
}
#[derive(Serialize, Deserialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Backend {
    Mithril,
    Talus,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    run: String,
    op: Op,
    backend: Backend,
    t: u8,
    n: u8,
    epoch: u64,
    current: String,
    pk: Vec<u8>,
    ids: Vec<u8>,
    msg: Vec<u8>,
    edgenet: bool,
}
fn valid_id(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

impl Plan {
    pub fn validate(&self) -> Result<Vec<u8>> {
        if !valid_id(&self.run)
            || !(2..=6).contains(&self.n)
            || !(2..=self.n).contains(&self.t)
            || self.msg.len() > 65536
        {
            return Err("invalid plan".into());
        }
        if self.backend == Backend::Talus && !matches!((self.t, self.n), (2, 2) | (2, 3) | (3, 5)) {
            return Err("unsupported TALUS roster".into());
        }
        if self.op == Op::Refresh && self.backend != Backend::Talus {
            return Err("Mithril does not support refresh".into());
        }
        if self.op == Op::Keygen {
            if !self.current.is_empty() || !self.pk.is_empty() || self.epoch != 0 {
                return Err("expected a new wallet".into());
            }
        } else if !valid_id(&self.current) || self.run == self.current || self.pk.len() != 1312 {
            return Err("invalid public wallet".into());
        }
        if self.op == Op::Sign {
            if self.ids.len() != self.t as usize
                || self.ids.windows(2).any(|p| p[0] >= p[1])
                || self.ids.iter().any(|i| *i >= self.n)
            {
                return Err("invalid signer set".into());
            }
        } else if self.ids != (0..self.n).collect::<Vec<_>>()
            || !self.msg.is_empty()
            || self.edgenet
        {
            return Err("setup requires whole roster".into());
        }
        let mut roles = self.ids.clone();
        if self.backend == Backend::Talus {
            roles.extend([self.n, self.n + 1]);
        }
        Ok(roles)
    }

    fn output_epoch(&self) -> Result<u64> {
        Ok(self
            .epoch
            .checked_add(u64::from(self.op == Op::Refresh))
            .ok_or("epoch overflow")?)
    }
    fn context(&self) -> Result<Vec<u8>> {
        if self.edgenet {
            let (sender, _) = solana::derive(&self.pk)?;
            solana::transfer(&self.msg, &sender)?;
            Ok(sender.to_vec())
        } else {
            Ok(Vec::new())
        }
    }
}

fn mithril_op(plan: &Plan, net: &mut Mesh, store: &Store) -> Result<(Vec<u8>, Vec<u8>)> {
    if plan.op == Op::Keygen {
        let (group, party) = mithril::keygen(net, plan.t, plan.n)?;
        let pk = group.public_key().to_vec();
        store.save(plan, &pk, &party.local_key().to_bytes()?, 0)?;
        return Ok((pk, Vec::new()));
    }
    let ctx = plan.context()?;
    let (counter, bytes) = store.load(plan)?;
    let key = ThresholdPrivateKey::from_bytes(&bytes)?;
    if key.id() != net.me || key.threshold() != (plan.t, plan.n) {
        return Err("wrong party".into());
    }
    let (group, mut party) =
        Participant::resume_local(key, plan.pk.as_slice().try_into()?, counter)?;
    store.save(
        plan,
        &plan.pk,
        &bytes,
        counter
            .checked_add(mithril::MAX_ATTEMPTS)
            .ok_or("counter overflow")?,
    )?;
    let sig = mithril::sign(net, &group, &mut party, &plan.msg, &ctx)?;
    Ok((plan.pk.clone(), sig))
}

fn talus_op(
    plan: &Plan,
    net: &mut Mesh,
    store: Option<&Store>,
    connect_setup: impl FnOnce(u8, u8) -> Result<Mesh>,
) -> Result<(Vec<u8>, Vec<u8>)> {
    let key = if let Some(local) = store {
        let mut setup = if plan.op == Op::Sign {
            None
        } else {
            Some(connect_setup(net.me, plan.n)?)
        };
        if let Some(m) = setup.as_mut() {
            m.bind_session(u128::from_str_radix(&plan.run, 16)?.to_be_bytes(), 1)?;
            m.agree(plan.run.as_bytes())?;
        }
        let candidate = if plan.op == Op::Keygen {
            talus::keygen(setup.as_mut().unwrap(), plan)?
        } else {
            let (_, bytes) = local.load(plan)?;
            let key = TalusKeyShare::open_local(
                &plan.pk,
                plan.t.into(),
                plan.n.into(),
                net.me as u16 + 1,
                &bytes,
            )?;
            if plan.op == Op::Refresh {
                talus::refresh(setup.as_mut().unwrap(), &key)?
            } else {
                key
            }
        };
        Some(candidate)
    } else {
        None
    };
    let keys = net.bytes(key.as_ref().map_or(&[], TalusKeyShare::public_key))?;
    let pk = keys[0].clone();
    if pk.len() != 1312
        || keys[..plan.ids.len()].iter().any(|other| other != &pk)
        || (plan.op != Op::Keygen && plan.pk != pk)
    {
        return Err("group mismatch".into());
    }
    net.agree(&pk)?;
    let mut run = talus::Ceremony {
        plan,
        net,
        key: key.as_ref(),
        pk: &pk,
    };
    let sig = if plan.op == Op::Sign {
        run.sign(&plan.ids, &plan.msg, &plan.context()?)?
    } else {
        run.probe()?;
        if let (Some(key), Some(local)) = (key.as_ref(), store) {
            local.save(plan, &pk, &key.seal_input(), 0)?;
        }
        Vec::new()
    };
    Ok((pk, sig))
}

#[derive(Deserialize)]
struct Endpoint {
    port: u16,
    token: String,
}
impl Endpoint {
    fn barrier(&self, phase: &str, id: u8, bytes: &[u8]) -> Result<()> {
        let url = format!("http://127.0.0.1:{}/{phase}/{id}", self.port);
        let resp = ureq::AgentBuilder::new()
            .redirects(0)
            .timeout(Duration::from_secs(45))
            .build()
            .post(&url)
            // The coordinator holds replies until the full roster arrives.
            // Free its HTTP readers immediately after each one-shot request.
            .set("Connection", "close")
            .set("Authorization", &format!("Bearer {}", self.token))
            .send_string(&format!("{:x}", Sha256::digest(bytes)))?;
        if resp.status() != 204 {
            return Err("coordinator rejected round".into());
        }
        Ok(())
    }
}

/// Execute exactly one local role. Only participant processes receive a store.
pub fn execute(dir: &Path, me: u8, paths: Option<(&Path, &Path)>) -> Result<String> {
    let raw = fs::read(dir.join("plan.json"))?;
    let plan: Plan = serde_json::from_slice(&raw)?;
    let roles = plan.validate()?;
    if !roles.contains(&me) || (me < plan.n) != paths.is_some() {
        return Err("role mismatch".into());
    }
    let store = paths
        .map(|(home, unlock)| Store::open(home, unlock, me, plan.op == Op::Keygen))
        .transpose()?;
    let endpoint: Endpoint = serde_json::from_slice(&fs::read(dir.join(format!("{me}.json")))?)?;
    endpoint.barrier("join", me, &raw)?;
    let mut net = Mesh::connect_ids(dir, me, roles)?;
    net.bind_session(u128::from_str_radix(&plan.run, 16)?.to_be_bytes(), 0)?;
    net.agree(&raw)?;
    let result = operate(&plan, &mut net, store.as_ref(), |id, n| {
        Mesh::connect(&dir.join("setup"), id, n)
    })?;
    let out = serde_json::to_string(&result)?;
    endpoint.barrier("ready", me, out.as_bytes())?;
    Ok(out)
}

fn operate(
    plan: &Plan,
    net: &mut Mesh,
    store: Option<&Store>,
    setup: impl FnOnce(u8, u8) -> Result<Mesh>,
) -> Result<serde_json::Value> {
    let (pk, sig) = match plan.backend {
        Backend::Mithril => mithril_op(plan, net, store.ok_or("missing local store")?)?,
        Backend::Talus => talus_op(plan, net, store, setup)?,
    };
    let (address, bump) = solana::derive(&pk)?;
    let mut result =
        serde_json::json!({"pk":pk,"address":address,"epoch":plan.output_epoch()?,"signature":sig});
    if plan.edgenet {
        let mut packet = plan.msg.clone();
        packet.extend([1, bump]);
        packet.extend(&pk);
        packet.extend(&sig);
        result["txid"] = solana::verify_packet(&packet)?.into();
        result["packet"] = serde_json::json!(packet);
    }
    Ok(result)
}
