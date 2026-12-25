//! Private full-mesh adapter. The preprocessor never gets online partials.
//! The combiner never receives masks or signing keys.
use super::{Plan, Result, mesh::Mesh};
use confium_tc_ml_dsa::{
    Error, Params,
    dkg_dealerless::*,
    talus::{self, PartialSignature, PresignatureShare, TalusKeyShare, ipc},
};
use ml_dsa::MlDsa44;
use multi_party_ml_dsa::threshold::verify_with_context;
use zeroize::{Zeroize, Zeroizing};

type Buffer = Zeroizing<Vec<u8>>;
const VECTOR: usize = 4 * 256 * 4; // ML-DSA-44 uses four polynomials for both k and l.

pub fn keygen(net: &mut Mesh, plan: &Plan) -> Result<TalusKeyShare> {
    let mut me = MlDsaDealerlessDkgParty::new(
        Params::of::<MlDsa44>(),
        u16::from(net.me) + 1,
        plan.t.into(),
        plan.n.into(),
    )?;
    let commitments: Vec<_> = net
        .broadcast(me.round1_commit().rho_commit)?
        .into_iter()
        .zip(1u16..)
        .map(|(rho_commit, party_id)| Round1Commitment {
            party_id,
            rho_commit,
        })
        .collect();
    let reveal = me.round2_reveal_rho(&commitments)?;
    let reveals: Vec<_> = net
        .broadcast(reveal.rho_share)?
        .into_iter()
        .zip(1u16..)
        .map(|(rho_share, party_id)| Round2RhoReveal {
            party_id,
            rho_share,
        })
        .collect();
    let DkgDealOutcome::Dealt { broadcast, shares } = me.round3_deal(&reveals)? else {
        return Err("DKG reveal rejected".into());
    };
    let mut public = Vec::new();
    for row in &broadcast.feldman_commitments {
        public.extend_from_slice(&ipc::encode(row));
    }
    public.extend_from_slice(broadcast.share_digests.as_flattened());
    let mut broadcasts = Vec::new();
    for (party_id, frame) in (1u16..).zip(net.bytes(&public)?) {
        let end = VECTOR * usize::from(plan.t);
        if frame.len() != end + 32 * usize::from(plan.n) {
            return Err("bad DKG commitments".into());
        }
        let mut rows = Vec::new();
        for row in frame[..end].chunks_exact(VECTOR) {
            rows.push(ipc::decode(row, 4)?.to_vec());
        }
        let digests = frame[end..]
            .chunks_exact(32)
            .map(|chunk| chunk.try_into().unwrap())
            .collect();
        broadcasts.push(Round3Broadcast {
            party_id,
            feldman_commitments: rows,
            share_digests: digests,
        });
    }
    let frames = net.exchange(|to| Zeroizing::new(shares[usize::from(to)].to_bytes()))?;
    drop(shares);
    let mut inbox = Vec::new();
    for (from, frame) in (1u16..).zip(frames) {
        let share = Round3Share::from_bytes(&frame)?;
        if share.from != from
            || share.to != u16::from(net.me) + 1
            || share.s1_share.len() != 4
            || share.s2_share.len() != 4
        {
            return Err("misrouted DKG message".into());
        }
        inbox.push(share);
    }
    match me.round4_verify_and_finalize(&broadcasts, &inbox)? {
        DkgFinalizeOutcome::Complete(key) => Ok(*key),
        _ => Err("DKG verification failed".into()),
    }
}

pub fn refresh(net: &mut Mesh, key: &TalusKeyShare) -> Result<TalusKeyShare> {
    let mut out = key.refresh_row()?;
    let inbox = net.exchange(|to| std::mem::take(&mut out[usize::from(to)]))?;
    Ok(key.apply_row(inbox)?)
}

fn encode_partial(mut p: PartialSignature) -> Buffer {
    let mut buf = Zeroizing::new(Vec::with_capacity(64 + 2 * VECTOR));
    buf.extend(p.presig_id);
    buf.extend(&p.c_tilde);
    buf.extend_from_slice(&ipc::encode(&p.w1));
    buf.extend_from_slice(&ipc::encode(&p.z_share));
    p.z_share.zeroize();
    buf
}

fn decode_partial(from: u8, buf: &[u8]) -> Result<PartialSignature> {
    if buf.len() != 64 + 2 * VECTOR {
        return Err("wrong partial size".into());
    }
    let w1 = ipc::decode(&buf[64..64 + VECTOR], 4)?;
    if w1.as_flattened().iter().any(|&x| x >= 44) {
        return Err("invalid high bits".into());
    }
    Ok(PartialSignature {
        presig_id: buf[..32].try_into()?,
        party_index: u16::from(from) + 1,
        params_tag: Params::of::<MlDsa44>().tag,
        c_tilde: buf[32..64].to_vec(),
        w1: w1.to_vec(),
        z_share: ipc::decode(&buf[64 + VECTOR..], 4)?.to_vec(),
    })
}

pub struct Ceremony<'a> {
    pub plan: &'a Plan,
    pub net: &'a mut Mesh,
    pub key: Option<&'a TalusKeyShare>,
    pub pk: &'a [u8],
}

impl Ceremony<'_> {
    pub fn sign(&mut self, ids: &[u8], msg: &[u8], ctx: &[u8]) -> Result<Vec<u8>> {
        let prep = self.plan.n;
        let combine = prep + 1;
        let net = &mut self.net;
        let t = u32::from(self.plan.t);
        let me = net.me;
        let prep_idx = net.ids.len() - 2;
        for _ in 0..128 {
            // Each attempt creates independent single-use material. The selected
            // recipient is the only process (besides prep) seeing its frame.
            let mut queues = if me == prep {
                talus::preprocess_batch::<MlDsa44>(self.pk, t, prep.into(), 1)?.per_party
            } else {
                Vec::new()
            };
            let mut incoming = net.exchange(|to| {
                if me == prep && ids.contains(&to) {
                    queues[usize::from(to)].pop().unwrap().into_private_frame()
                } else {
                    Buffer::default()
                }
            })?;
            drop(queues);
            let mut response = Buffer::default();
            if ids.contains(&me) {
                let key = self.key.ok_or("no signing share")?;
                let nonce = PresignatureShare::from_private_frame(
                    key,
                    std::mem::take(&mut incoming[prep_idx]),
                )?;
                response = encode_partial(talus::sign_partial(key, nonce, msg, ctx)?);
            }
            drop(incoming);
            let messages = net.exchange(|to| {
                if to == combine {
                    std::mem::take(&mut response)
                } else {
                    Buffer::default()
                }
            })?;
            let mut result = Vec::new();
            if me == combine {
                let mut parts = Vec::new();
                for (&from, frame) in net.ids.iter().zip(messages) {
                    if ids.contains(&from) {
                        parts.push(decode_partial(from, &frame)?);
                    }
                }
                if parts.len() != ids.len() {
                    return Err("incomplete partial set".into());
                }
                let outcome = talus::combine::<MlDsa44>(self.pk, t, &parts, msg, ctx);
                for part in &mut parts {
                    part.z_share.zeroize();
                }
                match outcome {
                    Ok(sig) => result = sig,
                    Err(Error::RestartRequired) => {}
                    Err(e) => return Err(e.into()),
                }
            }
            let sig = net.bytes(&result)?.pop().unwrap();
            if sig.is_empty() {
                continue;
            }
            verify_with_context(self.pk, msg, ctx, &sig)?;
            net.agree(&sig)?;
            return Ok(sig);
        }
        Err("signature retry limit".into())
    }

    pub fn probe(&mut self) -> Result<()> {
        let mut challenge = serde_json::to_vec(self.plan)?;
        challenge.extend_from_slice(self.pk);
        for mask in 1u8..1 << self.plan.n {
            if mask.count_ones() != u32::from(self.plan.t) {
                continue;
            }
            let ids: Vec<_> = (0..self.plan.n).filter(|i| mask & (1 << i) != 0).collect();
            challenge.push(mask);
            self.sign(&ids, &challenge, b"KunCipher/local/probe/v1")?;
            challenge.pop();
        }
        Ok(())
    }
}
