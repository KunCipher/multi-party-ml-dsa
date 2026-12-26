//! Read-only cross-chain verification of disposable TALUS vectors.
#![forbid(unsafe_code)]
use alloy_primitives::hex;
use anyhow::{Context, Result, anyhow, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use fips204::{
    ml_dsa_44, ml_dsa_65,
    traits::{SerDes, Verifier},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const CHAPEL: &str = "https://bsc-testnet-dataseed.bnbchain.org";
pub fn quantity(v: &Value) -> Result<u64> {
    Ok(u64::from_str_radix(
        v.as_str()
            .and_then(|s| s.strip_prefix("0x"))
            .context("invalid RPC quantity")?,
        16,
    )?)
}
fn decode(v: &Value) -> Result<Vec<u8>> {
    match v.as_str() {
        Some(s) => Ok(STANDARD.decode(s)?),
        None => Ok(serde_json::from_value(v.clone())?),
    }
}
struct Case {
    label: String,
    large: bool,
    pk: Vec<u8>,
    sig: Vec<u8>,
    msg: Vec<u8>,
    altered: Vec<u8>,
}
pub fn check(input: &Value, online: bool) -> Result<Value> {
    let rows = if input.is_array() {
        input
    } else {
        &input["vectors"]
    }
    .as_array()
    .context("missing vectors")?;
    let mut groups = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut cases = vec![];
    for row in rows {
        let algo = row["algorithm"].as_str().context("no algorithm")?;
        let t: u8 = serde_json::from_value(row["t"].clone())?;
        let n: u8 = serde_json::from_value(row["n"].clone())?;
        let epoch: u8 = serde_json::from_value(row["epoch"].clone())?;
        let group = format!("{algo} {t}/{n}");
        let label = format!("{group} {epoch}");
        ensure!(
            matches!(algo, "ML-DSA-44" | "ML-DSA-65")
                && matches!((t, n), (2, 2) | (2, 3) | (3, 5))
                && epoch <= 1
                && seen.insert(label.clone()),
            "duplicate or invalid vector"
        );
        let mut ids = (0..t).collect::<Vec<_>>();
        if epoch == 1 {
            ids[t as usize - 1] = n - 1;
        }
        ensure!(row["signers"] == json!(ids), "unexpected signers");
        let pk = decode(&row["pk"])?;
        let sig = decode(&row["signature"])?;
        let msg = decode(&row["message"])?;
        ensure!(
            groups.entry(group).or_insert_with(|| pk.clone()) == &pk,
            "key changed"
        );
        ensure!(
            msg == Sha256::new()
                .chain_update(b"KunCipher/EVM/verification-only/v1")
                .chain_update(&pk)
                .chain_update([t, n, epoch])
                .finalize()
                .as_slice(),
            "wrong challenge"
        );
        let mut altered = msg.clone();
        altered[0] ^= 1;
        let large = algo == "ML-DSA-65";
        let valid = if large {
            let key = ml_dsa_65::PublicKey::try_from_bytes(pk.as_slice().try_into()?)
                .map_err(|e| anyhow!(e))?;
            let s = sig.as_slice().try_into()?;
            key.verify(&msg, s, &[]) && !key.verify(&altered, s, &[])
        } else {
            let key = ml_dsa_44::PublicKey::try_from_bytes(pk.as_slice().try_into()?)
                .map_err(|e| anyhow!(e))?;
            let s = sig.as_slice().try_into()?;
            key.verify(&msg, s, &[]) && !key.verify(&altered, s, &[])
        };
        ensure!(valid, "verification failed: {label}");
        cases.push(Case {
            label,
            large,
            pk,
            sig,
            msg,
            altered,
        });
    }
    ensure!(seen.len() == 12, "incomplete vector set");
    let mut out = json!({"local":{"verified":cases.len(),"alteredRejected":cases.len(),"unchangedGroups":groups.len()}});
    ensure!(
        input.is_array() || out["local"] == input["local"],
        "unexpected local results"
    );
    if online {
        let mut networks = vec![];
        for (id, url) in [
            (97, CHAPEL),
            (56, "https://bsc-dataseed.bnbchain.org"),
            (1, "https://ethereum-rpc.publicnode.com"),
            (11155111, "https://ethereum-sepolia-rpc.publicnode.com"),
        ] {
            let rpc = |method, params| kuncipher_rpc::call(url, method, params);
            ensure!(
                quantity(&rpc("eth_chainId", json!([]))?)? == id,
                "unexpected chain ID"
            );
            let block = rpc("eth_blockNumber", json!([]))?;
            let mut checks = vec![];
            for c in &cases {
                if (id != 97 && !c.label.ends_with("2/3 1")) || (matches!(id, 97 | 56) && !c.large)
                {
                    continue;
                }
                let addresses: &[&str] = if matches!(id, 97 | 56) {
                    &["71"]
                } else if c.large {
                    &["13", "25"]
                } else {
                    &["12"]
                };
                for &addr in addresses {
                    let call = |msg: &Vec<u8>| {
                        let raw = match addr {
                            "71" => [&c.pk, msg, &c.sig],
                            "25" => [msg, &c.sig, &c.pk],
                            _ => [&c.pk, &c.sig, msg],
                        };
                        let data = hex::encode_prefixed(raw.map(|v| v.as_slice()).concat());
                        rpc(
                            "eth_call",
                            json!([{"to":format!("0x{addr:0>40}"),"data":data},block]),
                        )
                    };
                    let original = call(&c.msg)?;
                    let altered = call(&c.altered)?;
                    let valid =
                        original == format!("0x{:064x}", 1) && altered == format!("0x{:064x}", 0);
                    ensure!(
                        valid || (id != 97 && original == "0x" && altered == "0x"),
                        "unexpected precompile result on {id} at {addr}"
                    );
                    checks.push(json!({"label":c.label,"address":format!("0x{addr}"),"original":original,"altered":altered,"status":if valid{"verified"}else{"empty"}}));
                }
            }
            networks.push(json!({"id":id,"url":url,"block":quantity(&block)?,"checks":checks}));
        }
        out["networks"] = networks.into();
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn vectors() -> Value {
        serde_json::from_str(include_str!("../../../tests/fixtures/evm/evm-interop.json")).unwrap()
    }
    #[test]
    fn recorded_vectors() -> Result<()> {
        let mut data = vectors();
        assert_eq!(
            check(&data, false)?["local"],
            json!({"verified":12,"alteredRejected":12,"unchangedGroups":6})
        );
        let chapel = data["networks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == 97)
            .unwrap();
        let checks = chapel["checks"].as_array().unwrap();
        assert_eq!(checks.len(), 6);
        let labels: BTreeSet<_> = checks
            .iter()
            .map(|c| c["label"].as_str().unwrap().to_owned())
            .collect();
        let expected: BTreeSet<_> = data["vectors"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["algorithm"] == "ML-DSA-65")
            .map(|v| format!("ML-DSA-65 {}/{} {}", v["t"], v["n"], v["epoch"]))
            .collect();
        assert_eq!(labels, expected);
        for c in checks {
            assert_eq!(c["address"], "0x71");
            assert_eq!(c["original"], format!("0x{:064x}", 1));
            assert_eq!(c["altered"], format!("0x{:064x}", 0));
        }
        data["vectors"][0]["pk"] = data["vectors"][4]["pk"].clone();
        assert!(check(&data, false).is_err());
        Ok(())
    }
    #[test]
    fn reject_missing_and_repeated_cases() {
        let mut data = vectors();
        data["vectors"][1] = data["vectors"][0].clone();
        assert!(check(&data, false).is_err());
        data["vectors"].as_array_mut().unwrap().remove(1);
        assert!(check(&data, false).is_err());
    }

    #[test]
    fn edgenet_sizes() -> Result<()> {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/solana/edgenet-network.json"
        ))?;
        let packet = decode(&fixture["transactions"][0]["packet"])?;
        assert_eq!((packet[0], packet[164], packet.len()), (130, 1, 3898));
        for row in vectors()["vectors"].as_array().unwrap() {
            let size = decode(&row["pk"])?.len() + decode(&row["signature"])?.len();
            if row["algorithm"] == "ML-DSA-44" {
                assert_eq!(size, packet.len() - 166);
            } else {
                assert_eq!(size, 5261);
                assert!(size > 4096);
            }
        }
        Ok(())
    }
}
