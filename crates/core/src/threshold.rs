//! Experimental Mithril signing for ML-DSA-44, using threshold-ml-dsa 0.5.1.
//! The local driver shares an address space. See crates/cli/src/participant.rs for the IPC driver.
//! Never persist a round state or restore a snapshot of a signer.

use ml_dsa::{KeyInit, MlDsa44};
use rand_core::{OsRng, RngCore};
pub use threshold_ml_dsa::error::Error;
use threshold_ml_dsa::{
    coordinator, dkg,
    nonce::InMemoryNonceGuard,
    params::{PK_BYTES, SIG_BYTES, ThresholdParams, get_threshold_params},
    poly::{PolyVecK, PolyVecL},
    rss::ThresholdPrivateKey,
    sign,
};

pub type PublicKey = [u8; PK_BYTES];
pub type Signature = [u8; SIG_BYTES];
pub type Commitment = [u8; 32];

/// Check the final signature with a separate, ordinary FIPS 204 implementation.
pub fn verify(pk: &[u8], msg: &[u8], signature: &[u8]) -> Result<(), Error> {
    verify_with_context(pk, msg, &[], signature)
}

/// Pure ML-DSA-44 verification with an explicit FIPS 204 context.
pub fn verify_with_context(
    pk: &[u8],
    msg: &[u8],
    context: &[u8],
    signature: &[u8],
) -> Result<(), Error> {
    let key = ml_dsa::VerifyingKey::<MlDsa44>::new_from_slice(pk)
        .map_err(|_| Error::InvalidParameters)?;
    let signature =
        ml_dsa::Signature::<MlDsa44>::try_from(signature).map_err(|_| Error::InvalidSignature)?;
    if !key.verify_with_context(msg, context, &signature) {
        return Err(Error::InvalidSignature);
    }
    Ok(())
}

/// Public information only. Neither signing shares nor round secrets belong here.
#[derive(Clone)]
pub struct Group {
    pk: PublicKey,
    params: ThresholdParams,
}

/// One DKG output, owned by a single participant for its entire lifetime.
pub struct Participant {
    group: Group,
    key: ThresholdPrivateKey,
    guard: InMemoryNonceGuard,
}

impl Group {
    /// Run the backend DKG locally, keeping the resulting participants separate.
    /// The calling process controls every participant. Research use only.
    pub fn simulate(t: u8, n: u8) -> Result<(Self, Vec<Participant>), Error> {
        if !(2..=6).contains(&n) || !(2..=n).contains(&t) {
            return Err(Error::InvalidParameters);
        }
        let params = get_threshold_params(t, n).ok_or(Error::InvalidParameters)?;
        let mut context = [0; 32];
        OsRng.fill_bytes(&mut context);
        let (pk, keys, transcript) = dkg::simulate(t, n, context, &mut OsRng)?;
        drop(transcript);
        let group = Self { pk, params };
        let parties = keys
            .into_iter()
            .map(|key| Participant {
                group: group.clone(),
                key,
                guard: InMemoryNonceGuard::new(),
            })
            .collect();
        Ok((group, parties))
    }

    /// Accept the final DKG broadcast on one participant only.
    pub fn finalize_dkg(
        state: dkg::DkgAwaitingConfirm,
        confirms: &[dkg::DkgConfirmMsg],
    ) -> Result<(Self, Participant), Error> {
        let (pk, key) = state.finalize(confirms)?;
        let (t, n) = key.threshold();
        if !(2..=6).contains(&n) {
            return Err(Error::InvalidParameters);
        }
        let params = get_threshold_params(t, n).ok_or(Error::InvalidParameters)?;
        let group = Self { pk, params };
        let party = Participant {
            group: group.clone(),
            key,
            guard: InMemoryNonceGuard::new(),
        };
        Ok((group, party))
    }

    pub fn public_key(&self) -> &PublicKey {
        &self.pk
    }

    /// Select exactly t distinct IDs, numbered from zero. All broadcasts in
    /// this attempt must be delivered in the ascending order returned by ids().
    pub fn start<'a>(&'a self, ids: &[u8], msg: &'a [u8]) -> Result<Attempt<'a>, Error> {
        let mut sid = [0; 32];
        OsRng.fill_bytes(&mut sid);
        self.start_with_id(ids, msg, sid)
    }

    /// Peers must agree on a fresh session ID for each attempt, including retries.
    pub fn start_with_id<'a>(
        &'a self,
        ids: &[u8],
        msg: &'a [u8],
        sid: [u8; 32],
    ) -> Result<Attempt<'a>, Error> {
        self.start_with_context(ids, msg, sid, &[])
    }

    /// Bind one FIPS 204 context to the entire attempt. Never reuse the session ID.
    pub fn start_with_context<'a>(
        &'a self,
        ids: &[u8],
        msg: &'a [u8],
        sid: [u8; 32],
        context: &'a [u8],
    ) -> Result<Attempt<'a>, Error> {
        if context.len() > 255 || ids.len() != usize::from(self.params.t) {
            return Err(Error::InvalidParameters);
        }
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        if ids.iter().any(|&id| id >= self.params.n) || ids.windows(2).any(|p| p[0] == p[1]) {
            return Err(Error::InvalidParameters);
        }
        let mask = ids.iter().fold(0u8, |mask, id| mask | (1u8 << id));
        Ok(Attempt {
            group: self,
            ids,
            mask,
            msg,
            context,
            sid,
        })
    }

    /// In-process driver. Only selected participants are needed, even for t < n.
    pub fn sign_local(
        &self,
        parties: &mut [&mut Participant],
        msg: &[u8],
    ) -> Result<Signature, Error> {
        if parties.len() != usize::from(self.params.t) {
            return Err(Error::InvalidParameters);
        }
        let mut selected = parties.iter_mut().collect::<Vec<_>>();
        selected.sort_by_key(|p| p.id());
        let ids = selected.iter().map(|p| p.id()).collect::<Vec<_>>();
        for _ in 0..64 {
            let attempt = self.start(&ids, msg)?;
            let mut committed = Vec::new();
            let mut hashes = Vec::new();
            for p in &mut selected {
                let (state, hash) = p.commit(&attempt)?;
                committed.push(state);
                hashes.push(hash);
            }
            let mut pending = Vec::new();
            let mut reveals = Vec::new();
            for state in committed {
                let (next, reveal) = state.reveal(&hashes)?;
                pending.push(next);
                reveals.push(reveal);
            }
            let responses = pending
                .into_iter()
                .map(|state| state.respond(&reveals))
                .collect::<Result<Vec<_>, _>>()?;
            match attempt.finish(&reveals, responses) {
                Err(Error::InsufficientResponses) => continue,
                result => return result,
            }
        }
        Err(Error::InsufficientResponses)
    }
}

/// A single signing attempt. Retry with a fresh attempt after a sampling rejection.
pub struct Attempt<'a> {
    group: &'a Group,
    ids: Vec<u8>,
    mask: u8,
    msg: &'a [u8],
    context: &'a [u8],
    sid: [u8; 32],
}

impl Attempt<'_> {
    pub fn ids(&self) -> &[u8] {
        &self.ids
    }
    pub fn message(&self) -> &[u8] {
        self.msg
    }

    fn slots(&self) -> usize {
        usize::from(self.group.params.k_reps)
    }

    fn aggregate(&self, reveals: &[Vec<u8>]) -> Result<Vec<PolyVecK>, Error> {
        let size = sign::pack_w_single_size();
        if reveals.len() != self.ids.len() || reveals.iter().any(|r| r.len() != size * self.slots())
        {
            return Err(Error::InvalidParameters);
        }
        let packed = reveals
            .iter()
            .map(|r| r.chunks_exact(size).map(sign::unpack_w_single).collect())
            .collect::<Vec<_>>();
        coordinator::aggregate_commitments(&packed, self.slots())
    }

    /// Decode a fixed-size response from the authenticated sender. The first
    /// 32 bytes are the attempt ID, followed by little-endian coefficients.
    pub fn decode_response(&self, sender: u8, bytes: &[u8]) -> Result<Response, Error> {
        use threshold_ml_dsa::params::{L, N, Q};
        if !self.ids.contains(&sender)
            || bytes.len() != 32 + self.slots() * L * N * 4
            || bytes[..32] != self.sid
        {
            return Err(Error::InvalidShare);
        }
        let mut values = Vec::with_capacity(self.slots());
        let mut words = bytes[32..].chunks_exact(4);
        for _ in 0..self.slots() {
            let mut v = PolyVecL::zero();
            for poly in &mut v.polys {
                for c in &mut poly.coeffs {
                    let b = words.next().ok_or(Error::InvalidShare)?;
                    *c = i32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                    if !(0..Q).contains(c) {
                        return Err(Error::InvalidShare);
                    }
                }
            }
            values.push(v);
        }
        Ok(Response {
            id: sender,
            sid: self.sid,
            values,
        })
    }

    /// Combine only public round messages and verify the output with RustCrypto.
    pub fn finish(
        &self,
        reveals: &[Vec<u8>],
        responses: Vec<Response>,
    ) -> Result<Signature, Error> {
        if responses.len() != self.ids.len()
            || responses
                .iter()
                .zip(&self.ids)
                .any(|(r, id)| r.id != *id || r.sid != self.sid)
        {
            return Err(Error::InvalidParameters);
        }
        let w = self.aggregate(reveals)?;
        let parts = responses.into_iter().map(|r| r.values).collect::<Vec<_>>();
        let z = coordinator::aggregate_responses(&parts, self.slots())?;
        let sig = coordinator::combine_with_context(
            &self.group.pk,
            self.msg,
            self.context,
            &w,
            &z,
            &self.group.params,
        )?;
        verify_with_context(&self.group.pk, self.msg, self.context, &sig)?;
        Ok(sig)
    }
}

/// Local, single-use state after the first broadcast.
pub struct Committed<'a> {
    party: &'a Participant,
    attempt: &'a Attempt<'a>,
    own: Commitment,
    state: sign::StRound1,
}

/// Local, single-use state after the second broadcast.
pub struct Revealed<'a> {
    party: &'a Participant,
    attempt: &'a Attempt<'a>,
    hashes: Vec<Commitment>,
    state: sign::StRound2,
}

/// A public third-round message, bound to one sender and attempt.
pub struct Response {
    id: u8,
    sid: [u8; 32],
    values: Vec<PolyVecL>,
}

impl Response {
    /// Only the public third-round message is exported.
    pub fn encode(&self) -> Vec<u8> {
        let mut data = self.sid.to_vec();
        for v in &self.values {
            for p in &v.polys {
                for c in &p.coeffs {
                    data.extend_from_slice(&c.to_le_bytes());
                }
            }
        }
        data
    }
}

impl Participant {
    /// Store this party only. The caller must encrypt and authenticate the bytes.
    #[cfg(feature = "local-store")]
    pub fn local_key(&self) -> &ThresholdPrivateKey {
        &self.key
    }

    /// Resume authenticated local storage after reserving fresh counters durably.
    #[cfg(feature = "local-store")]
    pub fn resume_local(
        key: ThresholdPrivateKey,
        pk: PublicKey,
        next: u64,
    ) -> Result<(Group, Self), Error> {
        let (t, n) = key.threshold();
        if !(2..=6).contains(&n) || !key.matches_group(&pk) {
            return Err(Error::InvalidShare);
        }
        let params = get_threshold_params(t, n).ok_or(Error::InvalidParameters)?;
        let group = Group { pk, params };
        let guard = InMemoryNonceGuard::new().with_start_counter(key.guard_key_id(), next);
        Ok((group.clone(), Self { group, key, guard }))
    }

    pub fn id(&self) -> u8 {
        self.key.id()
    }

    /// Call only after independently authorizing the message and selected IDs.
    pub fn commit<'a>(
        &'a mut self,
        attempt: &'a Attempt<'a>,
    ) -> Result<(Committed<'a>, Commitment), Error> {
        if self.group.pk != attempt.group.pk || !attempt.ids.contains(&self.id()) {
            return Err(Error::InvalidShare);
        }
        let (own, state) = sign::round1_with_context(
            &self.key,
            &self.group.params,
            attempt.mask,
            attempt.msg,
            attempt.context,
            &attempt.sid,
            &mut OsRng,
            &mut self.guard,
        )?;
        Ok((
            Committed {
                party: self,
                attempt,
                own,
                state,
            },
            own,
        ))
    }
}

impl<'a> Committed<'a> {
    pub fn reveal(self, hashes: &[Commitment]) -> Result<(Revealed<'a>, Vec<u8>), Error> {
        let a = self.attempt;
        let (bytes, state) = sign::round2_with_context(
            &self.party.key,
            a.mask,
            a.msg,
            a.context,
            &a.sid,
            hashes,
            &self.own,
            self.state,
            &a.group.params,
        )?;
        Ok((
            Revealed {
                party: self.party,
                attempt: a,
                hashes: hashes.to_vec(),
                state,
            },
            bytes,
        ))
    }
}

impl Revealed<'_> {
    pub fn respond(self, reveals: &[Vec<u8>]) -> Result<Response, Error> {
        let a = self.attempt;
        let w = a.aggregate(reveals)?;
        let checked = sign::verify_all_round2_reveals_with_context(
            self.party.key.tr(),
            &a.ids,
            a.mask,
            a.msg,
            a.context,
            &a.sid,
            reveals,
            &self.hashes,
            a.slots(),
        )?;
        let values = sign::round3(&self.party.key, &w, self.state, &a.group.params, checked)?;
        Ok(Response {
            id: self.party.id(),
            sid: a.sid,
            values,
        })
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;

    // In-memory round trip of *unused* shares. Never reset nonce state for
    // a used key. This test deliberately provides no runtime import API.
    #[test]
    fn two_unused_backups_sign_without_the_third_party() -> Result<(), Error> {
        for missing in 0..3 {
            let (group, parties) = Group::simulate(2, 3)?;
            let backups = parties
                .into_iter()
                .filter(|p| p.id() != missing)
                .map(|p| p.key.to_bytes())
                .collect::<Result<Vec<_>, _>>()?;
            let mut restored = Vec::new();
            for bytes in backups {
                let key = ThresholdPrivateKey::from_bytes(&bytes)?;
                assert_ne!(key.id(), missing);
                restored.push(Participant {
                    group: group.clone(),
                    key,
                    guard: InMemoryNonceGuard::new(),
                });
            }
            let [a, b] = restored.as_mut_slice() else {
                unreachable!()
            };
            let msg = b"offline recovery test";
            assert!(group.sign_local(&mut [a], msg).is_err());
            let sig = group.sign_local(&mut [a, b], msg)?;
            verify(group.public_key(), msg, &sig)?;
        }
        Ok(())
    }
}
