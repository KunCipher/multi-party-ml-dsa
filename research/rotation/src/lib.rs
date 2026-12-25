//! Disposable single-process lab. All shares and presignatures coexist here.
//! Never import a real wallet or use this process as a signing service.
#![forbid(unsafe_code)]
use confium_tc_ml_dsa::{
    Error, Params,
    dkg_dealerless::run_dealerless_dkg_inprocess,
    talus::{self, TalusKeyShare},
};
use ml_dsa::MlDsa44;
use multi_party_ml_dsa::threshold::verify_with_context;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "../../../examples/party/solana.rs"]
pub mod solana;

const PROBE: &[u8] = b"KunCipher/refresh-lab/check/v1";

struct Member {
    epoch: u64,
    key: TalusKeyShare,
}

struct Generation {
    epoch: u64,
    members: Vec<Member>,
}

impl Generation {
    fn new(epoch: u64, keys: Vec<TalusKeyShare>) -> Self {
        Self {
            epoch,
            members: keys.into_iter().map(|key| Member { epoch, key }).collect(),
        }
    }

    fn prepare(&self) -> Result<Self> {
        let epoch = self.epoch.checked_add(1).ok_or("epoch exhausted")?;
        let keys: Vec<_> = self.members.iter().map(|m| &m.key).collect();
        Ok(Self::new(
            epoch,
            TalusKeyShare::refreshed_in_process::<MlDsa44>(&keys)?,
        ))
    }
}

/// Public identity stays fixed. Neither shares nor preprocessing material can
/// be imported/exported. All party IDs at this boundary are zero-based.
pub struct Lab {
    pk: Vec<u8>,
    t: usize,
    n: usize,
    active: Generation,
}

impl Lab {
    pub fn new(t: usize, n: usize) -> Result<Self> {
        if !matches!((t, n), (2, 2) | (2, 3) | (3, 5)) {
            return Err("unsupported lab roster".into());
        }
        let (pk, keys) = run_dealerless_dkg_inprocess(Params::of::<MlDsa44>(), t as u32, n as u32)?;
        let lab = Self {
            pk,
            t,
            n,
            active: Generation::new(0, keys),
        };
        lab.check(&lab.active)?;
        Ok(lab)
    }

    pub fn public_key(&self) -> &[u8] {
        &self.pk
    }
    pub fn epoch(&self) -> u64 {
        self.active.epoch
    }

    fn check(&self, candidate: &Generation) -> Result<()> {
        if candidate.members.len() != self.n {
            return Err("incomplete generation".into());
        }
        let mut challenge = Vec::from(self.pk.as_slice());
        challenge.extend([self.t as u8, self.n as u8]);
        challenge.extend(candidate.epoch.to_be_bytes());
        // Require every quorum to produce a fresh proof under the original key.
        for mask in 1u8..(1 << self.n) {
            if mask.count_ones() as usize != self.t {
                continue;
            }
            let ids: Vec<_> = (0..self.n).filter(|i| mask & (1 << i) != 0).collect();
            challenge.push(mask);
            self.sign(candidate, &ids, &challenge, PROBE)?;
            challenge.pop();
        }
        Ok(())
    }

    fn commit(&mut self, candidate: Generation) -> Result<()> {
        if self.epoch().checked_add(1) != Some(candidate.epoch) {
            return Err("unexpected generation".into());
        }
        self.check(&candidate)?;
        // Exclusive in-memory swap. Drop erases the previous TalusKeyShares.
        self.active = candidate;
        Ok(())
    }

    pub fn refresh(&mut self, expected: u64) -> Result<u64> {
        if expected != self.epoch() {
            return Err("stale refresh".into());
        }
        let candidate = self.active.prepare()?;
        self.commit(candidate)?;
        Ok(self.epoch())
    }

    fn sign(
        &self,
        generation: &Generation,
        ids: &[usize],
        msg: &[u8],
        ctx: &[u8],
    ) -> Result<Vec<u8>> {
        if ids.len() != self.t || ids.windows(2).any(|w| w[0] >= w[1]) {
            return Err("expected exactly t distinct, sorted signers".into());
        }
        for &i in ids {
            let member = generation.members.get(i).ok_or("unknown signer")?;
            if member.epoch != generation.epoch
                || member.key.public_key() != self.pk
                || member.key.party_index() as usize != i + 1
                || member.key.threshold() as usize != self.t
                || member.key.party_count() as usize != self.n
            {
                return Err("mixed epoch or roster".into());
            }
        }
        // Generate single-use preprocessing only after validating the roster.
        // Every rejected candidate consumes its presignatures.
        for _ in 0..128 {
            let mut batch =
                talus::preprocess_batch::<MlDsa44>(&self.pk, self.t as u32, self.n as u32, 1)?;
            let mut parts = Vec::with_capacity(self.t);
            for &i in ids {
                let presig = batch.per_party[i].pop().ok_or("empty presignature queue")?;
                parts.push(talus::sign_partial(
                    &generation.members[i].key,
                    presig,
                    msg,
                    ctx,
                )?);
            }
            match talus::combine::<MlDsa44>(&self.pk, self.t as u32, &parts, msg, ctx) {
                Err(Error::RestartRequired) => continue,
                Err(e) => return Err(e.into()),
                Ok(sig) => {
                    verify_with_context(&self.pk, msg, ctx, &sig)?;
                    return Ok(sig);
                }
            }
        }
        Err("candidate limit reached".into())
    }

    pub fn packet(&self, expected: u64, ids: &[usize], message: &[u8]) -> Result<Vec<u8>> {
        if expected != self.epoch() {
            return Err("stale signing request".into());
        }
        let (sender, bump) = solana::derive(&self.pk)?;
        solana::transfer(message, &sender)?;
        let sig = self.sign(&self.active, ids, message, &sender)?;
        let mut packet = message.to_vec();
        packet.extend([1, bump]);
        packet.extend(&self.pk);
        packet.extend(sig);
        solana::verify_packet(&packet)?;
        Ok(packet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_quorums_before_and_after_two_rotations() -> Result<()> {
        for (t, n) in [(2, 2), (2, 3), (3, 5)] {
            let mut lab = Lab::new(t, n)?;
            let original = lab.public_key().to_vec();
            let addr = solana::derive(&original)?;
            for epoch in 0..2 {
                assert_eq!(lab.refresh(epoch)?, epoch + 1);
                assert_eq!(lab.public_key(), original);
                assert_eq!(solana::derive(lab.public_key())?, addr);
                assert!(lab.refresh(epoch).is_err());
                assert_eq!(
                    lab.packet(epoch, &[], &[]).unwrap_err().to_string(),
                    "stale signing request"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn bad_candidate_cannot_replace_active_group() -> Result<()> {
        let mut lab = Lab::new(2, 3)?;
        let mut candidate = lab.active.prepare()?;
        candidate.members[0].epoch = 0;
        assert!(lab.commit(candidate).is_err());
        let mut incomplete = lab.active.prepare()?;
        incomplete.members.pop();
        assert!(lab.commit(incomplete).is_err());
        let stale = lab.active.prepare()?;
        // A mixture of two individually refreshed branches has the same
        // epoch and public key. It must still fail the signing preflight.
        let mut mixed = lab.active.prepare()?;
        mixed.members[2] = lab.active.prepare()?.members.remove(2);
        assert!(lab.commit(mixed).is_err());
        assert_eq!(lab.epoch(), 0);
        lab.check(&lab.active)?;
        lab.refresh(0)?;
        assert!(lab.commit(stale).is_err());
        lab.check(&lab.active)
    }

    #[test]
    fn mixed_shares_fail_even_if_relabelled_but_old_quorum_still_signs() -> Result<()> {
        let mut lab = Lab::new(2, 3)?;
        let mut next = lab.active.prepare()?;
        std::mem::swap(&mut next.members[1], &mut lab.active.members[1]);
        assert!(lab.sign(&next, &[0, 1], b"mixed", PROBE).is_err());
        next.members[1].epoch = 1;
        assert!(lab.sign(&next, &[0, 1], b"mixed", PROBE).is_err());
        next.members[1].epoch = 0;
        std::mem::swap(&mut next.members[1], &mut lab.active.members[1]);
        lab.check(&next)?;
        // Deliberately retain a complete old generation ONLY in this test.
        let old = std::mem::replace(&mut lab.active, next);
        lab.sign(&old, &[0, 2], b"retained old quorum", PROBE)?;
        for ids in [&[1, 1][..], &[0], &[1, 3], &[2, 0]] {
            assert!(lab.sign(&lab.active, ids, b"bad roster", PROBE).is_err());
        }
        Ok(())
    }
}
