//! Shared Mithril driver for one socket-connected signer.
use super::{Result, mesh::Mesh};
use multi_party_ml_dsa::threshold::{Error, Group, Participant};
use rand_core::{OsRng, RngCore};
use threshold_ml_dsa::dkg::*;
use zeroize::Zeroizing;

fn fresh(mesh: &mut Mesh) -> Result<[u8; 32]> {
    let mut random = [0u8; 32];
    OsRng.fill_bytes(&mut random);
    let mut id = [0; 32];
    for part in mesh.broadcast(random)? {
        for (b, r) in id.iter_mut().zip(part) {
            *b ^= r;
        }
    }
    Ok(id)
}

pub fn keygen(mesh: &mut Mesh, t: u8, n: u8) -> Result<(Group, Participant)> {
    let cfg = DkgConfig {
        t,
        n,
        me: mesh.me,
        context: fresh(mesh)?,
    };
    let (state, r) = DkgParty::start(cfg, &mut OsRng)?;
    let initial = mesh
        .broadcast((r.coin_commit, r.key_commits))?
        .into_iter()
        .zip(0u8..)
        .map(|((coin_commit, key_commits), from)| DkgRound0Msg {
            from,
            coin_commit,
            key_commits,
        })
        .collect::<Vec<_>>();
    let (state, r, private) = state.round1(&initial)?;
    let coins = mesh
        .broadcast((r.sid, r.coin))?
        .into_iter()
        .zip(0u8..)
        .map(|((sid, coin), from)| DkgCoinMsg { from, sid, coin })
        .collect::<Vec<_>>();
    // Secret material goes directly to its intended peer, never through the launcher.
    let incoming = mesh.exchange(|to| {
        let mut data = Zeroizing::new(Vec::with_capacity(68 * private.len()));
        for m in private.iter().filter(|m| m.to() == to) {
            data.extend_from_slice(&m.to_bytes())
        }
        data
    })?;
    drop(private);
    let mut mine = Vec::new();
    for (from, buf) in (0u8..).zip(incoming) {
        // DkgSeedMsg v2 has a fixed 68-byte wire representation.
        if buf.len() % 68 != 0 || buf.len() > 68 * 64 {
            return Err("invalid private frame".into());
        }
        for bytes in buf.chunks_exact(68) {
            let seed = DkgSeedMsg::from_bytes(bytes)?;
            if seed.to() != mesh.me || seed.from() != from {
                return Err("misrouted DKG seed".into());
            }
            mine.push(seed);
        }
    }
    let (state, r) = state.round2(&coins, mine, &mut OsRng)?;
    let commits = mesh
        .broadcast((r.sid, r.commits))?
        .into_iter()
        .zip(0u8..)
        .map(|((sid, commits), from)| DkgCommitMsg { from, sid, commits })
        .collect::<Vec<_>>();
    let (state, r) = state.round3(&commits)?;
    let reveals = mesh
        .broadcast((r.sid, r.t_parts))?
        .into_iter()
        .zip(0u8..)
        .map(|((sid, t_parts), from)| DkgRevealMsg { from, sid, t_parts })
        .collect::<Vec<_>>();
    let (state, r) = state.round4(&reveals)?;
    let confirms = mesh
        .broadcast(r.digest)?
        .into_iter()
        .zip(0u8..)
        .map(|(digest, from)| DkgConfirmMsg { from, digest })
        .collect::<Vec<_>>();
    let (group, party) = Group::finalize_dkg(state, &confirms)?;
    mesh.agree(group.public_key())?;
    Ok((group, party))
}

pub const MAX_ATTEMPTS: u64 = 64;

pub fn sign(
    mesh: &mut Mesh,
    group: &Group,
    party: &mut Participant,
    msg: &[u8],
    context: &[u8],
) -> Result<Vec<u8>> {
    mesh.agree(msg)?;
    for _ in 0..MAX_ATTEMPTS {
        let sid = fresh(mesh)?;
        let attempt = group.start_with_context(&mesh.ids, msg, sid, context)?;
        let (state, hash) = party.commit(&attempt)?;
        let hashes = mesh.broadcast(hash)?;
        let (state, reveal) = state.reveal(&hashes)?;
        let reveals = mesh.bytes(&reveal)?;
        let response = state.respond(&reveals)?;
        let wire = mesh.bytes(&response.encode())?;
        let responses = mesh
            .ids
            .iter()
            .zip(&wire)
            .map(|(&sender, data)| attempt.decode_response(sender, data))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        match attempt.finish(&reveals, responses) {
            Err(Error::InsufficientResponses) => continue,
            Err(e) => return Err(e.into()),
            Ok(sig) => {
                mesh.agree(&sig)?;
                return Ok(sig.to_vec());
            }
        }
    }
    Err(Error::InsufficientResponses.into())
}
