//! Wallet commands and process entry points. No private shares cross stdout.
#![forbid(unsafe_code)]
mod ceremony;
mod children;
mod edgenet;
mod network;
mod participant;
mod wallet;

use anyhow::{Context, Result, anyhow, ensure};
use clap::{Args, Parser, Subcommand};
use fips204::{
    ml_dsa_44::PublicKey,
    traits::{SerDes, Verifier},
};
use rand_core::{OsRng, RngCore};
use serde_json::{Value, json};
use std::{
    env,
    io::{self, Read},
    path::{Path, PathBuf},
};

fn protocol<T>(result: kuncipher_protocol::Result<T>) -> Result<T> {
    result.map_err(|e| anyhow!("{e}"))
}
fn random<const N: usize>() -> String {
    let mut buf = [0; N];
    OsRng.fill_bytes(&mut buf);
    hex::encode(buf)
}
fn csv(ids: &[u8]) -> String {
    ids.iter().map(u8::to_string).collect::<Vec<_>>().join(",")
}
fn bytes(value: &Value) -> Result<Vec<u8>> {
    Ok(serde_json::from_value(value.clone())?)
}
fn b58(raw: &[u8]) -> String {
    bs58::encode(raw).into_string()
}
fn verify(pk: &[u8], sig: &[u8], msg: &[u8], ctx: &[u8]) -> Result<()> {
    let key = PublicKey::try_from_bytes(pk.try_into()?).map_err(|s| anyhow!(s))?;
    ensure!(
        key.verify(msg, sig.try_into()?, ctx),
        "independent ML-DSA-44 verification failed"
    );
    Ok(())
}

#[derive(Parser)]
#[command(name = "kc", about = "Disposable threshold ML-DSA wallets")]
struct Cli {
    #[command(subcommand)]
    command: Action,
}
#[derive(Args)]
struct Group {
    #[arg(long, default_value_t = 3)]
    n: u8,
    #[arg(long, value_delimiter = ',', default_value = "0,2")]
    active: Vec<u8>,
}
#[derive(Args)]
struct Config {
    #[arg(long,default_value="talus",value_parser=["talus","mithril"])]
    backend: String,
    #[arg(long, default_value_t = 2)]
    t: u8,
    #[arg(long, default_value_t = 3)]
    n: u8,
}
#[derive(Subcommand)]
enum WalletOp {
    Keygen(Config),
    Sign {
        #[arg(long)]
        epoch: u64,
        #[arg(long, value_delimiter = ',', required = true)]
        active: Vec<u8>,
        #[arg(long)]
        edgenet: bool,
    },
    Refresh {
        #[arg(long)]
        epoch: u64,
    },
}
#[derive(Subcommand)]
enum Action {
    /// Persist local shares and sign stdin or refresh the wallet.
    Wallet {
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        manual: bool,
        #[command(subcommand)]
        op: WalletOp,
    },
    /// Run fresh Mithril participants over Unix sockets.
    Ceremony {
        #[command(flatten)]
        group: Group,
        #[arg(long, default_value = "KunCipher research")]
        message: String,
    },
    /// Transfer one local test output between two ephemeral groups.
    Ledger(Group),
    /// Run a loopback TLS cluster with one node per role.
    Cluster(Config),
    /// Forward opaque peer connections without terminating TLS.
    Relay {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8370)]
        port: u16,
    },
    /// Initialize, pin or operate a single network participant.
    Net {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Create or verify disposable Edgenet transfers. Offline by default.
    Solana(edgenet::Options),
}
fn main() -> Result<()> {
    let argv = env::args().collect::<Vec<_>>();
    if argv.get(1).is_some_and(|s| s == "oneshot") {
        return protocol(participant::run());
    }
    if argv.get(1).is_some_and(|s| s == "party") {
        ensure!(
            matches!(argv.len(), 4 | 6),
            "expected session, role and optional storage paths"
        );
        let paths = (argv.len() == 6).then(|| (Path::new(&argv[4]), Path::new(&argv[5])));
        println!(
            "{}",
            protocol(kuncipher_protocol::execute(
                Path::new(&argv[2]),
                argv[3].parse()?,
                paths
            ))?
        );
        return Ok(());
    }
    match Cli::parse().command {
        Action::Net { args } => protocol(kuncipher_protocol::network::cli(&args))?,
        Action::Relay { host, port } => network::relay(host, port)?,
        Action::Solana(opts) => edgenet::run(opts)?,
        Action::Ceremony { group, message } => {
            let c = ceremony::Group::start(group.n, group.active, false)?;
            let signed = c.sign(message.as_bytes())?;
            println!(
                "{}",
                json!({"pk":hex::encode(signed.pk),"signature":hex::encode(signed.sig)})
            );
        }
        Action::Ledger(group) => ceremony::transfer(group.n, group.active)?,
        Action::Cluster(cfg) => {
            let cluster = network::Cluster::new(&cfg.backend, cfg.t, cfg.n)?;
            let first = cluster.run("keygen", 0, &[], &[])?;
            let mut ops = vec![("sign", 0, (0..cfg.t).collect::<Vec<_>>())];
            if cfg.backend == "talus" {
                ops.extend([
                    ("refresh", 0, vec![]),
                    ("sign", 1, (0..cfg.t - 1).chain([cfg.n - 1]).collect()),
                ]);
            }
            for (op, epoch, ids) in ops {
                let out = cluster.run(
                    op,
                    epoch,
                    &ids,
                    if op == "sign" {
                        b"KunCipher TLS test"
                    } else {
                        &[]
                    },
                )?;
                ensure!(
                    out["pk"] == first["pk"] && out["address"] == first["address"],
                    "wallet changed"
                );
                println!("{op} {} {}", out["epoch"], b58(&bytes(&out["address"])?));
            }
        }
        Action::Wallet { root, manual, op } => {
            let wallet = wallet::Wallet {
                root: std::path::absolute(root)?,
                manual,
            };
            let r = match op {
                WalletOp::Keygen(c) => wallet.run(
                    "keygen",
                    Some((&c.backend, c.t, c.n)),
                    None,
                    &[],
                    &[],
                    false,
                )?,
                WalletOp::Sign {
                    epoch,
                    active,
                    edgenet,
                } => {
                    let mut msg = Vec::new();
                    io::stdin().take(65537).read_to_end(&mut msg)?;
                    ensure!(msg.len() <= 65536, "message too large");
                    wallet.run("sign", None, Some(epoch), &active, &msg, edgenet)?
                }
                WalletOp::Refresh { epoch } => {
                    wallet.run("refresh", None, Some(epoch), &[], &[], false)?
                }
            };
            let mut public = json!({"address":b58(&bytes(&r["address"])?),"epoch":r["epoch"]});
            for k in ["pk", "signature", "packet"] {
                if let Some(v) = r.get(k)
                    && !v.as_array().context("expected bytes")?.is_empty()
                {
                    public[k] = hex::encode(bytes(v)?).into();
                }
            }
            if let Some(txid) = r.get("txid") {
                public["txid"] = txid.clone();
            }
            println!("{public}");
        }
    }
    Ok(())
}
