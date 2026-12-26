//! One disposable 2-of-3 TALUS group. Only public outputs cross the process boundary.
use confium_tc_ml_dsa::{
    Error, Params,
    dkg_dealerless::run_dealerless_dkg_inprocess,
    talus::{self, TalusKeyShare},
};
use ml_dsa::MlDsa65;
use multi_party_ml_dsa::verify_detached;
use serde_json::json;
use std::io::{Read, Write};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn run() -> Result<()> {
    let (pk, mut shares) = run_dealerless_dkg_inprocess(Params::of::<MlDsa65>(), 2, 3)?;
    println!("{}", json!({"pk": pk}));
    std::io::stdout().flush()?;
    for (index, ids) in [[0, 1], [0, 2], [1, 2]].into_iter().enumerate() {
        if index == 1 {
            shares =
                TalusKeyShare::refreshed_in_process::<MlDsa65>(&shares.iter().collect::<Vec<_>>())?;
        }
        if shares.len() != 3
            || shares
                .iter()
                .enumerate()
                .any(|(i, k)| k.public_key() != pk || usize::from(k.party_index()) != i + 1)
        {
            return Err("unexpected public key or roster".into());
        }
        let mut digest = [0; 32];
        std::io::stdin().read_exact(&mut digest)?;
        let mut signature = None;
        for _ in 0..128 {
            let mut batch = talus::preprocess_batch::<MlDsa65>(&pk, 2, 3, 1)?;
            let mut parts = Vec::new();
            for id in ids {
                let one = batch.per_party[id].pop().ok_or("missing presignature")?;
                parts.push(talus::sign_partial(&shares[id], one, &digest, &[])?);
            }
            match talus::combine::<MlDsa65>(&pk, 2, &parts, &digest, &[]) {
                Err(Error::RestartRequired) => continue,
                Err(err) => return Err(err.into()),
                Ok(sig) => {
                    signature = Some(sig);
                    break;
                }
            }
        }
        let sig = signature.ok_or("retry limit")?;
        verify_detached(&pk, &digest, &sig)?;
        println!(
            "{}",
            json!({"epoch":u8::from(index>0),"signers":ids,"signature":sig})
        );
        std::io::stdout().flush()?;
    }
    Ok(())
}
