use crate::{
    bytes,
    children::{Children, agree, directory},
    csv, protocol, verify,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub struct Group {
    jobs: Children,
    _dir: tempfile::TempDir,
    ids: Vec<u8>,
    pub pk: Vec<u8>,
    edgenet: bool,
}
pub struct Signed {
    pub pk: Vec<u8>,
    pub sig: Vec<u8>,
}
impl Group {
    pub fn start(n: u8, mut ids: Vec<u8>, edgenet: bool) -> Result<Self> {
        ids.sort_unstable();
        ensure!(
            (2..=6).contains(&n)
                && ids.len() >= 2
                && ids.iter().all(|&id| id < n)
                && ids.windows(2).all(|p| p[0] < p[1]),
            "invalid signing roster"
        );
        let dir = directory()?;
        let mut jobs = Children::default();
        for i in 0..n {
            jobs.spawn(
                dir.path(),
                i,
                &[
                    "oneshot".into(),
                    dir.path().display().to_string(),
                    i.to_string(),
                    n.to_string(),
                    csv(&ids),
                    if edgenet {
                        "--edgenet".into()
                    } else {
                        "--announce".into()
                    },
                ],
                false,
            )?;
        }
        let pk = bytes(&agree(jobs.wait(true, 45, || Ok(()))?)?)?;
        ensure!(pk.len() == 1312, "invalid public key size");
        Ok(Self {
            jobs,
            _dir: dir,
            ids,
            pk,
            edgenet,
        })
    }
    pub fn sign(mut self, msg: &[u8]) -> Result<Signed> {
        ensure!(msg.len() <= 65536, "message too long");
        for i in 0..self.jobs.jobs.len() {
            self.jobs.send(i, msg)?;
        }
        let rows = self.jobs.wait(false, 90, || Ok(()))?;
        let signature = bytes(&rows[self.ids[0] as usize]["signature"])?;
        for (i, row) in rows.iter().enumerate() {
            ensure!(
                row["id"] == i && bytes(&row["pk"])? == self.pk,
                "role or public key changed"
            );
            if self.ids.contains(&(i as u8)) {
                ensure!(bytes(&row["signature"])? == signature, "signature mismatch");
            } else {
                ensure!(row["signature"].is_null(), "inactive participant signed");
            }
            if self.edgenet {
                ensure!(
                    row["txid"] == kuncipher_solana::txid(msg),
                    "unexpected transaction ID"
                );
            }
        }
        let ctx = if self.edgenet {
            protocol(kuncipher_solana::derive(&self.pk))?.0.to_vec()
        } else {
            vec![]
        };
        verify(&self.pk, &signature, msg, &ctx)?;
        Ok(Signed {
            pk: self.pk,
            sig: signature,
        })
    }
}

const DOMAIN: &str = "KunCipher/local-ml-dsa-44/v1";
fn account(pk: &[u8]) -> String {
    hex::encode(Sha256::digest(pk))
}
struct Output {
    id: String,
    owner: String,
    amount: u64,
}
impl Output {
    fn spend(&mut self, payment: &Value, signed: &Signed) -> Result<()> {
        ensure!(
            payment["network"] == DOMAIN
                && payment["input"] == self.id
                && payment["amount"] == self.amount
                && payment["from"] == self.owner
                && self.owner == account(&signed.pk),
            "invalid or spent output"
        );
        let dest = payment["to"].as_str().context("missing recipient")?;
        ensure!(hex::decode(dest)?.len() == 32, "invalid recipient");
        let msg = serde_json::to_vec(payment)?;
        verify(&signed.pk, &signed.sig, &msg, &[])?;
        self.id = format!("{}:0", hex::encode(Sha256::digest(&msg)));
        self.owner = dest.to_owned();
        Ok(())
    }
}
pub fn transfer(n: u8, ids: Vec<u8>) -> Result<()> {
    let recipient = Group::start(n, ids.clone(), false)?.sign(b"KunCipher/local-recipient/v1")?;
    let sender = Group::start(n, ids, false)?;
    let mut output = Output {
        id: "genesis:0".into(),
        owner: account(&sender.pk),
        amount: 100,
    };
    let payment = json!({"network":DOMAIN,"input":output.id,"amount":100,"from":output.owner,"to":account(&recipient.pk)});
    let signed = sender.sign(&serde_json::to_vec(&payment)?)?;
    output.spend(&payment, &signed)?;
    ensure!(
        output.owner == account(&recipient.pk) && output.spend(&payment, &signed).is_err(),
        "replay accepted"
    );
    println!(
        "{}",
        json!({"output":output.id,"owner":output.owner,"amount":output.amount})
    );
    Ok(())
}
