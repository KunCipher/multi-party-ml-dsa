//! Public fixtures for reproducibility research only. Deterministic DKG
//! markers are public. Never use the resulting accounts for funds.
//! No network, storage, wallet import, or production RNG changes.
use ml_dsa::{Keypair, MlDsa44, SigningKey};
use multi_party_ml_dsa::threshold::{Group, Participant, PublicKey};
use rand_chacha::ChaCha20Rng;
use rand_core::{OsRng, RngCore, SeedableRng};
use sha2::{Digest, Sha256};
use threshold_ml_dsa::{
    dkg::{self, DkgConfig, DkgParty},
    params::get_threshold_params,
    rss::{ThresholdPrivateKey, keygen_from_seed},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "../examples/party/solana.rs"]
mod solana;

#[test]
fn same_input_different_keygen_algorithms() -> Result<()> {
    // SIMD-0759 seed mapping, then compare the two KeyGen interfaces on xi.
    let xi: [u8; 32] = Sha256::new()
        .chain_update(b"solana-ml-dsa-44-key-derive-v1")
        .chain_update([0x42; 32])
        .finalize()
        .into();
    let reference = SigningKey::<MlDsa44>::from_seed(&xi.into())
        .verifying_key()
        .encode();
    let standard = solana::derive(&reference)?.0;
    let mut accounts = vec![standard];
    for (t, n) in [(2, 2), (2, 3), (3, 5)] {
        let params = get_threshold_params(t, n).unwrap();
        let (pk, shares) = keygen_from_seed(&xi, &params)?;
        assert_eq!(shares.len(), n as usize);
        let (again, _) = keygen_from_seed(&xi, &params)?;
        assert_eq!(pk, again);
        assert_ne!(&pk[..], &reference[..]);
        let account = solana::derive(&pk)?.0;
        assert_ne!(standard, account);
        println!(
            "{t}/{n} dealer same input as FIPS, same address = {}",
            standard == account
        );
        accounts.push(account);
    }
    assert_ne!(accounts[1], accounts[2]);
    Ok(())
}

#[test]
fn fixed_context_alone_is_insufficient() -> Result<()> {
    for (t, n) in [(2, 2), (2, 3), (3, 5)] {
        let (pk, shares, _) = dkg::simulate(t, n, [9; 32], &mut OsRng)?;
        let (other, _, _) = dkg::simulate(t, n, [9; 32], &mut OsRng)?;
        assert_ne!(solana::derive(&pk)?.0, solana::derive(&other)?.0);
        let size = shares[0].to_bytes()?.len();
        for key in shares {
            let bytes = key.to_bytes()?;
            assert_eq!(bytes.len(), size);
            let restored = ThresholdPrivateKey::from_bytes(&bytes)?;
            assert_eq!(restored.guard_key_id(), key.guard_key_id());
            assert!(restored.to_bytes()?.as_slice() == bytes.as_slice());
        }
        println!("{t}/{n} unencrypted share bytes per participant = {size}");
    }
    Ok(())
}

// One deterministic test stream per party for round 0 only. The index is a
// fixture label, not a standardized HD path or a production derivation scheme.
// Use fresh entropy for the round 2 signing secret, sessions and signatures.
fn replay(roots: &[u8], account: u32, omit_last: bool) -> Result<(Group, Vec<Participant>)> {
    let n = u8::try_from(roots.len())?;
    let mut context = [0; 32];
    context[..4].copy_from_slice(&account.to_be_bytes());
    context[4] = n;
    let mut starts = Vec::new();
    let mut commitments = Vec::new();
    for me in 0..n - u8::from(omit_last) {
        let mut seed = context;
        seed[5] = me;
        seed[6] = roots[me as usize]; // public marker for this test participant
        let cfg = DkgConfig {
            t: 2,
            n,
            me,
            context,
        };
        let (party, commitment) = DkgParty::start(cfg, &mut ChaCha20Rng::from_seed(seed))?;
        starts.push(party);
        commitments.push(commitment);
    }
    let mut states = Vec::new();
    let mut coins = Vec::new();
    let mut mail: Vec<Vec<_>> = (0..n).map(|_| Vec::new()).collect();
    for party in starts {
        let (state, coin, messages) = party.round1(&commitments)?;
        states.push(state);
        coins.push(coin);
        for message in messages {
            mail[message.to() as usize].push(message);
        }
    }
    let (states, commits): (Vec<_>, Vec<_>) = states
        .into_iter()
        .zip(mail)
        .map(|(p, inbox)| p.round2(&coins, inbox, &mut OsRng))
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .unzip();
    let (states, reveals): (Vec<_>, Vec<_>) = states
        .into_iter()
        .map(|p| p.round3(&commits))
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .unzip();
    let (states, confirms): (Vec<_>, Vec<_>) = states
        .into_iter()
        .map(|p| p.round4(&reveals))
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .unzip();
    let mut group: Option<Group> = None;
    let mut parties = Vec::new();
    for state in states {
        let (g, p) = Group::finalize_dkg(state, &confirms)?;
        if let Some(prior) = &group {
            assert_eq!(prior.public_key(), g.public_key());
        }
        group = Some(g);
        parties.push(p);
    }
    Ok((group.unwrap(), parties))
}

fn signed_packet(group: &Group, parties: &mut [Participant]) -> Result<()> {
    let (sender, bump) = solana::derive(group.public_key())?;
    let mut msg = vec![130, 1, 0, 1, 12, 0, 0, 0];
    msg.extend([0x12; 32]); // synthetic blockhash
    msg.extend([1, 3]);
    msg.extend(sender);
    msg.extend([0x34; 32]);
    msg.extend([0; 32]);
    msg.extend(10_000u32.to_le_bytes());
    msg.extend(32_768u32.to_le_bytes());
    msg.extend([2, 2, 12, 0, 0, 1, 2, 0, 0, 0]);
    msg.extend(1_000_000u64.to_le_bytes());
    let expected = solana::txid(&msg);
    let ids = [0, parties.last().unwrap().id()];
    let (first, rest) = parties.split_first_mut().unwrap();
    let last = rest.last_mut().unwrap();
    for _ in 0..64 {
        let mut sid = [0; 32];
        OsRng.fill_bytes(&mut sid);
        let attempt = group.start_with_context(&ids, &msg, sid, &sender)?;
        let (a, h0) = first.commit(&attempt)?;
        let (b, h1) = last.commit(&attempt)?;
        let (a, r0) = a.reveal(&[h0, h1])?;
        let (b, r1) = b.reveal(&[h0, h1])?;
        let reveals = [r0, r1];
        let responses = vec![a.respond(&reveals)?, b.respond(&reveals)?];
        match attempt.finish(&reveals, responses) {
            Err(multi_party_ml_dsa::threshold::Error::InsufficientResponses) => continue,
            Err(e) => return Err(e.into()),
            Ok(sig) => {
                let mut packet = msg.clone();
                packet.extend([1, bump]);
                packet.extend(group.public_key());
                packet.extend(sig);
                assert_eq!(solana::verify_packet(&packet)?, expected);
                return Ok(());
            }
        }
    }
    Err("retry limit".into())
}

#[test]
fn all_original_inputs_reproduce_group_and_sign() -> Result<()> {
    for roots in [&[10, 20][..], &[10, 20, 30][..]] {
        let original: PublicKey = *replay(roots, 0, false)?.0.public_key();
        // Pin public test vectors so changes in RNG consumption or transcript
        // encoding cannot silently redefine the account during an upgrade.
        let expected = match roots.len() {
            2 => "eb0aa0e2a0e9740d9a948afa5221f51011b1d3fb3f27462aaadfe813cb5088fe",
            3 => "cd14b07f554585bd2a6d49593936f9a046b6dc4b0ce7c146a59ddd30583f097a",
            _ => unreachable!(),
        };
        assert_eq!(format!("{:x}", Sha256::digest(original)), expected);
        let (restored, mut participants) = replay(roots, 0, false)?;
        assert_eq!(&original, restored.public_key());
        let account = solana::derive(&original)?.0;
        assert_eq!(account, solana::derive(restored.public_key())?.0);
        signed_packet(&restored, &mut participants)?;
        assert_ne!(
            account,
            solana::derive(replay(roots, 1, false)?.0.public_key())?.0
        );
        let mut replaced = roots.to_vec();
        replaced[0] += 1;
        assert_ne!(
            account,
            solana::derive(replay(&replaced, 0, false)?.0.public_key())?.0
        );
    }
    Ok(())
}

#[test]
fn two_signers_cannot_repeat_three_party_setup() {
    let Err(err) = replay(&[10, 20, 30], 0, true) else {
        panic!("DKG accepted a missing commitment");
    };
    assert!(matches!(
        err.downcast_ref::<threshold_ml_dsa::error::Error>(),
        Some(threshold_ml_dsa::error::Error::DkgMalformedMessage)
    ));
}
