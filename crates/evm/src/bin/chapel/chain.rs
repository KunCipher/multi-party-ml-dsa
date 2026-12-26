use super::{
    keccak256,
    plan::{AMOUNTS, DEPOSIT, Plan, Request, groupKeyHashCall, nonceCall},
    quantity, rpc, save,
};
use alloy_primitives::{Address, B256, U256, hex};
use alloy_sol_types::SolCall;
use anyhow::{Context, Result, bail, ensure};
use k256::ecdsa::SigningKey;
use serde_json::{Value, json};
use std::{fs, path::Path, thread, time::Duration};

pub fn balance(a: Address) -> Result<u64> {
    quantity(&rpc("eth_getBalance", json!([a, "latest"]))?)
}
pub fn pending(a: Address) -> Result<u64> {
    quantity(&rpc("eth_getTransactionCount", json!([a, "pending"]))?)
}
fn nonce_data() -> String {
    hex::encode_prefixed(nonceCall {}.abi_encode())
}
fn nonce(a: Address) -> Result<u64> {
    quantity(&rpc(
        "eth_call",
        json!([{"to":a,"data":nonce_data()},"latest"]),
    )?)
}
fn paid(p: &Plan, i: usize, receipt: &Value) -> Result<Value> {
    let logs = receipt["logs"].as_array().context("no logs")?;
    let mut expected = U256::from(AMOUNTS[i]).to_be_bytes::<32>().to_vec();
    expected.extend_from_slice(p.digest(i).as_slice());
    let topics = json!([
        keccak256("Paid(uint256,address,uint256,bytes32)"),
        B256::from(U256::from(i)),
        p.from.into_word()
    ]);
    ensure!(
        logs.iter().any(
            |log| serde_json::from_value::<Address>(log["address"].clone()).ok() == Some(p.wallet)
                && log["topics"] == topics
                && log["data"] == hex::encode_prefixed(&expected)
        ),
        "missing payment event {i}"
    );
    Ok(
        json!({"sequence":i,"signers":p.payments[i].signers,"epoch":p.payments[i].epoch,"recipient":p.from,"amountWei":AMOUNTS[i].to_string(),"gasUsed":quantity(&receipt["gasUsed"])?,"digest":p.digest(i)}),
    )
}
pub fn simulate(p: &Plan, requests: &[Request], needed: u64, path: &Path) -> Result<()> {
    let mut calls = vec![];
    for (i, r) in requests.iter().enumerate() {
        let mut call = r.call(p.from);
        call["nonce"] = format!("0x{:x}", p.start + i as u64).into();
        call["gas"] = format!("0x{:x}", r.gas).into();
        calls.push(call);
    }
    calls.push(json!({"from":p.from,"to":p.wallet,"data":nonce_data()}));
    let result = rpc(
        "eth_simulateV1",
        json!([{"blockStateCalls":[{"stateOverrides":{(p.from.to_string()):{"balance":format!("0x{needed:x}")}},"calls":calls}]},"latest"]),
    )?;
    let rows = result[0]["calls"].as_array().context("missing calls")?;
    ensure!(
        rows.len() == 5
            && rows.iter().all(|r| r["status"] == "0x1")
            && quantity(&rows[4]["returnData"])? == 3,
        "sequential simulation failed"
    );
    let runtime = rows[0]["returnData"].as_str().context("missing runtime")?;
    ensure!(runtime.len() > 100, "empty deployment");
    let mut payments = vec![];
    for (i, &amount) in AMOUNTS.iter().enumerate() {
        payments.push(paid(p, i, &rows[i + 1])?);
        let state = json!({(p.wallet.to_string()):{"code":runtime,"balance":format!("0x{DEPOSIT:x}"),"stateDiff":{(format!("0x{:064x}",0)):format!("0x{i:064x}")}}});
        let call = |data: Vec<u8>| {
            rpc(
                "eth_call",
                json!([{"from":p.from,"to":p.wallet,"data":hex::encode_prefixed(data)},"latest",state]),
            )
        };
        ensure!(call(p.encode(i, amount))? == "0x", "payment failed");
        ensure!(
            call(p.encode(i, amount + 1)).is_err_and(|e| e.to_string().contains("unauthorized")),
            "altered payment check failed"
        );
        if i > 0 {
            ensure!(
                call(p.encode(i - 1, AMOUNTS[i - 1]))
                    .is_err_and(|e| e.to_string().contains("stale")),
                "replay check failed"
            );
        }
    }
    let summary = json!({"mode":"simulation","chainId":97,"from":p.from,"wallet":p.wallet,"hash":p.hash,"finalNonce":3,"deploymentGas":quantity(&rows[0]["gasUsed"])?,"payments":payments});
    save(path, &summary)?;
    println!("{summary}");
    Ok(())
}
pub fn send(
    p: &Plan,
    requests: &[Request],
    key: &SigningKey,
    price: u64,
    path: &Path,
) -> Result<()> {
    let mut record = if path.try_exists()? {
        serde_json::from_slice(&fs::read(path)?)?
    } else {
        json!({"chainId":97,"from":p.from,"wallet":p.wallet,"hash":p.hash,"transactions":[]})
    };
    ensure!(
        record["chainId"] == 97
            && serde_json::from_value::<Address>(record["from"].clone())? == p.from
            && serde_json::from_value::<Address>(record["wallet"].clone())? == p.wallet
            && record["hash"] == json!(p.hash)
            && record["transactions"]
                .as_array()
                .is_some_and(|a| a.len() <= 4),
        "receipt mismatch"
    );
    for (i, req) in requests.iter().enumerate() {
        let previous = &record["transactions"][i];
        let seq = p.start + i as u64;
        let price = if previous.is_null() {
            price
        } else {
            previous["gasPrice"]
                .as_str()
                .context("missing gas price")?
                .parse()?
        };
        let raw = req.signed(key, seq, price)?;
        let id = keccak256(&raw);
        if !previous.is_null() {
            ensure!(previous["txid"] == json!(id), "transaction mismatch");
            if !previous["block"].is_null() {
                continue;
            }
        }
        if previous.is_null() || rpc("eth_getTransactionByHash", json!([id]))?.is_null() {
            ensure!(pending(p.from)? == seq, "unexpected pending nonce");
            if i > 0 {
                ensure!(nonce(p.wallet)? == i as u64 - 1, "unexpected wallet nonce");
            }
            ensure!(
                quantity(&rpc("eth_estimateGas", json!([req.call(p.from)]))?)? <= req.gas,
                "gas limit exceeded"
            );
            if previous.is_null() {
                record["transactions"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"txid":id,"gasPrice":price.to_string()}));
                save(path, &record)?;
            }
            ensure!(
                rpc(
                    "eth_sendRawTransaction",
                    json!([hex::encode_prefixed(&raw)])
                )? == json!(id),
                "unexpected transaction hash"
            );
            println!("Submitted {id}");
        }
        let mut r = Value::Null;
        for _ in 0..30 {
            thread::sleep(Duration::from_millis(800));
            r = rpc("eth_getTransactionReceipt", json!([id]))?;
            if !r.is_null() {
                break;
            }
        }
        if r.is_null() {
            bail!("transaction pending: {id}");
        }
        ensure!(
            r["status"] == "0x1" && r["transactionHash"] == json!(id),
            "transaction failed or receipt mismatch"
        );
        let entry = &mut record["transactions"][i];
        if i == 0 {
            ensure!(
                serde_json::from_value::<Address>(r["contractAddress"].clone())? == p.wallet,
                "wrong wallet"
            );
            let data = hex::encode_prefixed(groupKeyHashCall {}.abi_encode());
            ensure!(
                rpc("eth_call", json!([{"to":p.wallet,"data":data},"latest"]))? == json!(p.hash),
                "group key mismatch"
            );
        } else {
            let payment = paid(p, i - 1, &r)?;
            for name in ["signers", "epoch", "amountWei"] {
                entry[name] = payment[name].clone();
            }
        }
        entry["gasUsed"] = quantity(&r["gasUsed"])?.into();
        entry["block"] = quantity(&r["blockNumber"])?.into();
        save(path, &record)?;
        println!("Confirmed {id}");
    }
    ensure!(
        nonce(p.wallet)? == 3 && balance(p.wallet)? == 0,
        "unexpected final state"
    );
    Ok(())
}
