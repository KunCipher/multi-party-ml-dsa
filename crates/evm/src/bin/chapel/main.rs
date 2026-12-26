//! Testnet-only self-funded BSC wallet. Only the explicit send action submits transactions.
#![forbid(unsafe_code)]
mod chain;
mod plan;
mod signer;
use alloy_primitives::{Address, hex, keccak256};
use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};
use k256::ecdsa::SigningKey;
use kuncipher_evm::{CHAPEL, quantity};
use plan::Plan;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;

#[derive(Parser)]
struct Args {
    #[arg(value_enum, default_value = "address")]
    mode: Mode,
}
#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Mode {
    Address,
    Offline,
    Simulate,
    Send,
    #[value(hide = true)]
    Signer,
}
fn rpc(method: &str, params: Value) -> Result<Value> {
    kuncipher_rpc::call(CHAPEL, method, params)
}
fn save(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    let dir = path.parent().context("missing parent")?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(tmp.as_file_mut(), value)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    fs::File::open(dir)?.sync_all()?;
    Ok(())
}
fn load_key(path: &Path) -> Result<SigningKey> {
    if !path.try_exists()? {
        let key = SigningKey::random(&mut rand_core::OsRng);
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(path)?;
        let text = Zeroizing::new(hex::encode_prefixed(key.to_bytes()));
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        return Ok(key);
    }
    let m = path.symlink_metadata()?;
    ensure!(
        m.is_file() && m.permissions().mode() & 0o077 == 0,
        "private relay key required"
    );
    let data = Zeroizing::new(fs::read_to_string(path)?);
    let raw = Zeroizing::new(hex::decode(data.trim())?);
    Ok(SigningKey::from_slice(&raw)?)
}
fn main() -> Result<()> {
    let mode = Args::parse().mode;
    if mode == Mode::Signer {
        return signer::run().map_err(|e| anyhow::anyhow!("{e}"));
    }
    if mode == Mode::Offline {
        let code = plan::compile()?;
        let key = SigningKey::random(&mut rand_core::OsRng);
        let from = Address::from_private_key(&key);
        let plan = Plan::create(from, 0, &code)?;
        plan.validate(from, &code)?;
        for (i, req) in plan.requests(code).iter().enumerate() {
            let raw = req.signed(&key, i as u64, 100_000_000)?;
            println!("Offline request {i} ({} bytes)", raw.len());
        }
        return Ok(());
    }
    let dir = env::var_os("CHAPEL_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".kuncipher-chapel")))
        .context("Set CHAPEL_HOME")?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)?;
    let info = dir.symlink_metadata()?;
    ensure!(
        info.is_dir() && info.permissions().mode() & 0o077 == 0,
        "private CHAPEL_HOME required"
    );
    let lock = fs::File::open(&dir)?;
    lock.try_lock().context("Chapel session busy")?;
    let state = dir.join("plan.json");
    let receipt = dir.join("receipt.json");
    let key_path = dir.join("relay.key");
    ensure!(
        !receipt.exists() || state.exists(),
        "missing plan for existing receipt"
    );
    ensure!(
        !state.exists() || key_path.exists(),
        "missing relay key for existing plan"
    );
    let key = load_key(&key_path)?;
    let from = Address::from_private_key(&key);
    println!("Chapel relay {from}");
    ensure!(
        quantity(&rpc("eth_chainId", json!([]))?)? == 97,
        "wrong chain ID"
    );
    let funds = chain::balance(from)?;
    println!("Balance (wei) {funds}");
    if mode == Mode::Address {
        return Ok(());
    }
    let code = plan::compile()?;
    let plan: Plan = if state.try_exists()? {
        serde_json::from_slice(&fs::read(&state)?)?
    } else {
        Plan::create(from, chain::pending(from)?, &code)?
    };
    plan.validate(from, &code)?;
    if !state.exists() {
        save(&state, &plan)?;
    }
    let price = quantity(&rpc("eth_gasPrice", json!([]))?)?;
    ensure!((1..=1_000_000_000).contains(&price), "unsafe gas price");
    let requests = plan.requests(code);
    let needed: u64 = requests.iter().map(|r| r.value + r.gas * price).sum();
    println!(
        "Predicted contract {}. Maximum including deposit (wei) {needed}",
        plan.wallet
    );
    if mode == Mode::Simulate {
        return chain::simulate(&plan, &requests, needed, &dir.join("simulation.json"));
    }
    ensure!(
        mode == Mode::Send && (funds >= needed || receipt.exists()),
        "insufficient tBNB"
    );
    chain::send(&plan, &requests, &key, price, &receipt)
}
