//! Live calls require --live. Receipt checks only use the embedded packet and metadata.
use crate::{
    b58, bytes, ceremony::Group, children::directory, network::Cluster, protocol, verify,
    wallet::Wallet,
};
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use kuncipher_refresh_lab::Lab;
use kuncipher_solana::{derive, message, verify_packet};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs,
    io::{Seek, Write},
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
const RPC: &str = "https://edgenet.solana.com";
const GENESIS: &str = "AE5oKD8UMTERYvmqBFaUepp6YFXUHzaeZfsxm4swKqFC";
#[derive(clap::Args)]
pub struct Options {
    #[arg(long,conflicts_with_all=["live","receipt","driver"])]
    verify: Option<PathBuf>,
    #[arg(long)]
    live: bool,
    #[arg(long)]
    receipt: Option<PathBuf>,
    #[arg(long, value_enum, default_value = "mithril")]
    driver: Driver,
}
#[derive(Clone, Copy, clap::ValueEnum, PartialEq)]
enum Driver {
    Mithril,
    Rotation,
    Multiprocess,
    Network,
}

enum Engine {
    Fresh(Option<Group>),
    Lab(Box<Lab>),
    Local(tempfile::TempDir),
    Tls(Cluster),
}
struct Account {
    engine: Engine,
    pk: Vec<u8>,
    address: [u8; 32],
    n: u8,
}
impl Account {
    fn new(driver: Driver, n: u8) -> Result<Self> {
        let (engine, pk) = match driver {
            Driver::Mithril => {
                let g = Group::start(n, vec![0, n - 1], true)?;
                let pk = g.pk.clone();
                (Engine::Fresh(Some(g)), pk)
            }
            Driver::Rotation => {
                let lab = protocol(Lab::new(2, n.into()))?;
                let pk = lab.public_key().to_owned();
                (Engine::Lab(Box::new(lab)), pk)
            }
            Driver::Multiprocess => {
                let dir = directory()?;
                let out = Wallet {
                    root: dir.path().into(),
                    manual: false,
                }
                .run("keygen", Some(("talus", 2, n)), None, &[], &[], false)?;
                (Engine::Local(dir), bytes(&out["pk"])?)
            }
            Driver::Network => {
                let c = Cluster::new("talus", 2, n)?;
                let out = c.run("keygen", 0, &[], &[])?;
                (Engine::Tls(c), bytes(&out["pk"])?)
            }
        };
        let address = protocol(derive(&pk))?.0;
        Ok(Self {
            engine,
            pk,
            address,
            n,
        })
    }
    fn sign(&mut self, msg: &[u8], epoch: u64, ids: &[u8]) -> Result<Vec<u8>> {
        let packet = match &mut self.engine {
            Engine::Fresh(g) => {
                let signed = g.take().context("group already used")?.sign(msg)?;
                let mut packet = msg.to_vec();
                packet.extend([1, protocol(derive(&signed.pk))?.1]);
                packet.extend(signed.pk);
                packet.extend(signed.sig);
                packet
            }
            Engine::Lab(lab) => {
                if epoch > 0 {
                    protocol(lab.refresh(epoch - 1))?;
                }
                protocol(lab.packet(
                    epoch,
                    &ids.iter().map(|i| *i as usize).collect::<Vec<_>>(),
                    msg,
                ))?
            }
            Engine::Local(dir) => {
                let w = Wallet {
                    root: dir.path().into(),
                    manual: false,
                };
                if epoch > 0 {
                    w.run("refresh", None, Some(epoch - 1), &[], &[], false)?;
                }
                let out = w.run("sign", None, Some(epoch), ids, msg, true)?;
                bytes(&out["packet"])?
            }
            Engine::Tls(c) => {
                if epoch > 0 {
                    c.run("refresh", epoch - 1, &[], &[])?;
                }
                let out = c.run("edgenet", epoch, ids, msg)?;
                ensure!(out["epoch"] == epoch, "epoch mismatch");
                bytes(&out["packet"])?
            }
        };
        protocol(verify_packet(&packet))?;
        ensure!(
            packet.starts_with(msg) && packet[166..1478] == self.pk,
            "payment or key mismatch"
        );
        verify(&self.pk, &packet[1478..], msg, &self.address)?;
        Ok(packet)
    }
}
fn rpc(method: &str, params: Value) -> Result<Value> {
    kuncipher_rpc::call(RPC, method, params)
}
fn wait(mut query: impl FnMut() -> Result<Value>) -> Result<Value> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(75) {
        let result = query()?;
        if !result.is_null() {
            return Ok(result);
        }
        thread::sleep(Duration::from_secs(1));
    }
    bail!("Edgenet confirmation timed out")
}
fn number(v: &Value) -> Result<u64> {
    v.as_u64().context("expected unsigned integer")
}
fn balances(r: &Value) -> Result<()> {
    let amount = number(&r["lamports"])?;
    let before = &r["preBalances"];
    let after = &r["postBalances"];
    ensure!(
        r["confirmationStatus"] == "finalized"
            && number(&before[0])?.checked_sub(number(&after[0])?)
                == Some(
                    amount
                        .checked_add(number(&r["fee"])?)
                        .context("balance overflow")?
                )
            && number(&after[1])?.checked_sub(number(&before[1])?) == Some(amount),
        "inconsistent receipt balances"
    );
    Ok(())
}
fn submit(row: &mut Value) -> Result<()> {
    let data = &row["packet"];
    let sim = rpc(
        "simulateTransaction",
        json!([data,{"encoding":"base64","sigVerify":true,"commitment":"confirmed"}]),
    )?;
    ensure!(
        sim["value"].get("err") == Some(&Value::Null),
        "simulation failed: {sim}"
    );
    let id = rpc(
        "sendTransaction",
        json!([data,{"encoding":"base64","skipPreflight":false,"preflightCommitment":"confirmed","maxRetries":3}]),
    )?;
    ensure!(id == row["txid"], "unexpected transaction ID");
    println!("Submitted {id}");
    let confirmed = wait(|| {
        rpc(
            "getTransaction",
            json!([id,{"encoding":"base64","maxSupportedTransactionVersion":2,"commitment":"finalized"}]),
        )
    })?;
    ensure!(
        confirmed["meta"].get("err") == Some(&Value::Null)
            && confirmed["transaction"] == json!([data, "base64"]),
        "unexpected finalized transaction"
    );
    row["slot"] = number(&confirmed["slot"])?.into();
    row["confirmationStatus"] = "finalized".into();
    for field in ["fee", "preBalances", "postBalances"] {
        row[field] = confirmed["meta"][field].clone();
    }
    balances(row)
}

fn check(evidence: &Value) -> Result<()> {
    let rows = evidence["transactions"]
        .as_array()
        .context("missing transfers")?;
    let live = match evidence["network"].as_str() {
        Some("offline") => false,
        Some("edgenet") => true,
        None if rows.len() == 2 => true,
        _ => bail!("unknown network"),
    };
    ensure!(
        !live || (evidence["genesis"] == GENESIS && evidence["rpc"] == RPC),
        "unexpected network"
    );
    // Legacy Mithril receipts predate the driver and epoch fields.
    let mithril = evidence["driver"] == "mithril" || evidence.get("network").is_none();
    ensure!(
        rows.len() == if mithril { 2 } else { 4 },
        "incomplete transfer sequence"
    );
    let mut seen = HashSet::new();
    let mut keys = [vec![], vec![]];
    for (i, row) in rows.iter().enumerate() {
        let side = i % 2;
        let epoch = i / 2;
        let packet = B64.decode(row["packet"].as_str().context("missing packet")?)?;
        let id = protocol(verify_packet(&packet))?;
        ensure!(
            row["txid"] == id && seen.insert(id),
            "duplicate or incorrect transaction ID"
        );
        let key = &packet[166..1478];
        let sender = &packet[42..74];
        let recipient = &packet[74..106];
        verify(key, &packet[1478..], &packet[..164], sender)?;
        if epoch == 0 {
            keys[side] = key.to_vec();
        }
        ensure!(
            keys[side] == key
                && row["roster"] == format!("2/{}", side + 2)
                && row["sender"] == b58(sender)
                && row["recipient"] == b58(recipient)
                && row["recipient"] == rows[1 - side]["sender"],
            "wallet mismatch"
        );
        ensure!(
            row["lamports"] == u64::from_le_bytes(packet[156..164].try_into()?)
                && row["lamports"] == [3_000_000, 1_000_000, 2_000_000, 1_500_000][i],
            "wrong payment amount"
        );
        if !mithril {
            ensure!(
                row["epoch"] == epoch && row["signers"] == json!([0, 1 + side * epoch]),
                "epoch or signer mismatch"
            );
        } else if evidence["driver"] == "mithril" {
            ensure!(
                row["epoch"] == 0 && row["signers"] == json!([0, 1 + side]),
                "unexpected Mithril roster"
            );
        }
        if live {
            balances(row)?;
        }
    }
    println!("Verified {} transfers", rows.len());
    Ok(())
}

pub fn run(opts: Options) -> Result<()> {
    if let Some(path) = opts.verify {
        return check(&serde_json::from_slice(&fs::read(path)?)?);
    }
    let mut file = opts.receipt.map(fs::File::create_new).transpose()?;
    let mut evidence = json!({"network":"offline","transactions":[]});
    if opts.live {
        ensure!(
            rpc("getGenesisHash", json!([]))? == GENESIS,
            "wrong Edgenet genesis"
        );
        evidence = json!({"network":"edgenet","rpc":RPC,"genesis":GENESIS,"transactions":[]});
    }
    let mut accounts = [Account::new(opts.driver, 2)?, Account::new(opts.driver, 3)?];
    if opts.live {
        let address = b58(&accounts[0].address);
        evidence["airdrop"] = rpc("requestAirdrop", json!([address, 10_000_000]))?;
        wait(|| {
            let balance = rpc("getBalance", json!([address,{"commitment":"confirmed"}]))?;
            Ok(if number(&balance["value"])? >= 10_000_000 {
                balance
            } else {
                Value::Null
            })
        })?;
    }
    let rotate = opts.driver != Driver::Mithril;
    match opts.driver {
        Driver::Mithril => evidence["driver"] = "mithril".into(),
        Driver::Network => evidence["driver"] = "kc-party-net".into(),
        Driver::Multiprocess => evidence["driver"] = "kc-party".into(),
        _ => {}
    }
    for (i, amount) in [3_000_000, 1_000_000, 2_000_000, 1_500_000]
        .into_iter()
        .take(if rotate { 4 } else { 2 })
        .enumerate()
    {
        let epoch = (i / 2) as u64;
        let recipient = accounts[1 - i % 2].address;
        let account = &mut accounts[i % 2];
        let recent: [u8; 32] = if opts.live {
            let result = rpc("getLatestBlockhash", json!([{"commitment":"confirmed"}]))?;
            bs58::decode(
                result["value"]["blockhash"]
                    .as_str()
                    .context("missing blockhash")?,
            )
            .into_vec()?
            .try_into()
            .map_err(|_| anyhow::anyhow!("wrong blockhash length"))?
        } else {
            [account.n + epoch as u8 * 10; 32]
        };
        let msg = protocol(message(&account.address, &recipient, amount, &recent))?;
        let ids = [
            0,
            if rotate && epoch == 0 {
                1
            } else {
                account.n - 1
            },
        ];
        let packet = account.sign(&msg, epoch, &ids)?;
        let mut row = json!({"packet":B64.encode(&packet),"txid":kuncipher_solana::txid(&msg),"sender":b58(&account.address),"recipient":b58(&recipient),"roster":format!("2/{}",account.n),"lamports":amount,"epoch":epoch,"signers":ids});
        if opts.live {
            submit(&mut row)?;
        }
        println!(
            "{} epoch {epoch} {} {}",
            row["roster"], row["sender"], row["txid"]
        );
        evidence["transactions"].as_array_mut().unwrap().push(row);
        if let Some(out) = file.as_mut() {
            out.rewind()?;
            serde_json::to_writer_pretty(&mut *out, &evidence)?;
            out.write_all(b"\n")?;
            let len = out.stream_position()?;
            out.set_len(len)?;
            out.sync_all()?;
        }
    }
    check(&evidence)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_partial_refresh_and_mismatched_epochs() {
        let mut data: Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/solana/edgenet-network.json"
        ))
        .unwrap();
        data["transactions"][3]["epoch"] = 0.into();
        assert!(check(&data).is_err());
        data["transactions"].as_array_mut().unwrap().truncate(2);
        assert!(check(&data).is_err());
    }

    #[test]
    fn receipts_and_tampering() -> Result<()> {
        for name in [
            "edgenet",
            "edgenet-rotation",
            "edgenet-multiprocess",
            "edgenet-network",
        ] {
            let path = format!(
                "{}/../../tests/fixtures/solana/{name}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let mut data: Value = serde_json::from_slice(&fs::read(path)?)?;
            check(&data)?;
            let row = &mut data["transactions"][0];
            let packet = B64.decode(row["packet"].as_str().unwrap())?;
            for i in [0, 42, 74, 106, 138, 156, 164, 165, 166, 3897] {
                let mut bad = packet.clone();
                bad[i] ^= 1;
                assert!(verify_packet(&bad).is_err());
            }
            assert!(verify_packet(&packet[..3897]).is_err());
            for ctx in [&packet[74..106], &[]] {
                assert!(verify(&packet[166..1478], &packet[1478..], &packet[..164], ctx).is_err());
            }
            row["fee"] = json!(u64::MAX);
            assert!(check(&data).is_err());
        }
        Ok(())
    }
}
