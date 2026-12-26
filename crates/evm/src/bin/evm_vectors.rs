//! Disposable interoperability vectors. No private material leaves this process.
//! Both epochs share a public key. Only the second epoch uses refreshed shares.
#![forbid(unsafe_code)]
use confium_tc_ml_dsa::{
    Error, Params,
    dkg_dealerless::run_dealerless_dkg_inprocess,
    talus::{self, TalusKeyShare},
};
use ml_dsa::{KeyInit, MlDsa44, MlDsa65, MlDsaParams, Signature, VerifyingKey};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn vectors<P: MlDsaParams>(algorithm: &str, t: usize, n: usize) -> Result<Vec<Value>> {
    let (pk, original) = run_dealerless_dkg_inprocess(Params::of::<P>(), t as u32, n as u32)?;
    let verifier = VerifyingKey::<P>::new_from_slice(&pk).map_err(|_| "bad group key")?;
    let refreshed = TalusKeyShare::refreshed_in_process::<P>(&original.iter().collect::<Vec<_>>())?;
    let mut results = Vec::new();
    for (epoch, shares) in [original, refreshed].into_iter().enumerate() {
        if shares.len() != n || shares.iter().any(|k| k.public_key() != pk) {
            return Err("refresh changed the group".into());
        }
        let ids: Vec<_> = if epoch == 0 {
            (0..t).collect()
        } else {
            (0..t - 1).chain([n - 1]).collect()
        };
        let selected: Vec<_> = shares
            .into_iter()
            .enumerate()
            .filter_map(|(i, k)| ids.contains(&i).then_some(k))
            .collect();
        let msg: [u8; 32] = Sha256::new()
            .chain_update(b"KunCipher/EVM/verification-only/v1")
            .chain_update(&pk)
            .chain_update([t as u8, n as u8, epoch as u8])
            .finalize()
            .into();
        let mut signature = None;
        for _ in 0..16 {
            let batch = talus::preprocess_batch::<P>(&pk, t as u32, n as u32, 8)?;
            let queues = batch
                .per_party
                .into_iter()
                .enumerate()
                .filter_map(|(i, q)| ids.contains(&i).then_some(q))
                .collect();
            match talus::sign_one_round::<P>(&selected, queues, &pk, t as u32, &msg, &[]) {
                Err(Error::RejectionBudgetExhausted { .. }) => continue,
                Err(e) => return Err(e.into()),
                Ok(sig) => {
                    signature = Some(sig);
                    break;
                }
            }
        }
        let sig = signature.ok_or("signing retries exhausted")?;
        let parsed = Signature::<P>::try_from(sig.as_slice()).map_err(|_| "bad signature")?;
        let mut changed = msg;
        changed[0] ^= 1;
        if !verifier.verify_with_context(&msg, &[], &parsed)
            || verifier.verify_with_context(&changed, &[], &parsed)
        {
            return Err("unexpected verification result".into());
        }
        results.push(json!({"algorithm":algorithm,"t":t,"n":n,"epoch":epoch,
            "signers":ids,"pk":pk,"message":msg,"signature":sig}));
    }
    Ok(results)
}

fn main() -> Result<()> {
    let mut rows = Vec::new();
    for (t, n) in [(2, 2), (2, 3), (3, 5)] {
        rows.extend(vectors::<MlDsa44>("ML-DSA-44", t, n)?);
        rows.extend(vectors::<MlDsa65>("ML-DSA-65", t, n)?);
    }
    println!("{}", serde_json::to_string(&rows)?);
    Ok(())
}
