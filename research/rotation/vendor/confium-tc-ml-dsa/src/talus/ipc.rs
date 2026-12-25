//! Local, fixed ML-DSA-44 codec. Only for a trusted host with private peer sockets.
//! A nonce frame is consumed immediately. Never log, persist or replay it.
use super::*;
use crate::{
    dealer::{RandomCoefficients, share_vector},
    poly::Q,
    refresh::add_vectors,
};
use ml_dsa::MlDsa44;
use zeroize::Zeroizing;
type Bytes = Zeroizing<Vec<u8>>;

/// Encode a bounded vector for this host's versioned session.
pub fn encode(polys: &[Poly]) -> Bytes {
    let mut buf = Zeroizing::new(Vec::with_capacity(polys.len() * 4 * N));
    for c in polys.as_flattened() {
        buf.extend(c.to_le_bytes());
    }
    buf
}

/// Reject truncated, oversized and noncanonical coefficients.
pub fn decode(buf: &[u8], count: usize) -> Result<Zeroizing<Vec<Poly>>> {
    if count > 32 || buf.len() != count * N * 4 {
        return Err(Error::MalformedMessage("vector length"));
    }
    let mut out = Zeroizing::new(vec![[0; N]; count]);
    for (dst, src) in out.as_flattened_mut().iter_mut().zip(buf.chunks_exact(4)) {
        *dst = u32::from_le_bytes(src.try_into().unwrap());
        if *dst >= Q {
            return Err(Error::MalformedMessage("invalid coefficient"));
        }
    }
    Ok(out)
}

fn validate(t: u32, n: u32, id: u16) -> Result<()> {
    if !matches!((t, n), (2, 2) | (2, 3) | (3, 5)) || id == 0 || u32::from(id) > n {
        return Err(Error::RosterConfig("unsupported local roster"));
    }
    Ok(())
}

impl TalusKeyShare {
    /// Output for authenticated local storage only.
    pub fn seal_input(&self) -> Bytes {
        encode(&self.s1)
    }

    /// The caller must authenticate the roster, epoch and public key with the ciphertext.
    pub fn open_local(pk: &[u8], t: u32, n: u32, id: u16, data: &[u8]) -> Result<Self> {
        validate(t, n, id)?;
        let p = Params::of::<MlDsa44>();
        if pk.len() != p.public_key_bytes {
            return Err(Error::MalformedShare("public key size"));
        }
        let mut secret = decode(data, p.l)?;
        Ok(Self::from_parts(
            p,
            t,
            n,
            id,
            pk.to_vec(),
            std::mem::take(&mut *secret),
        ))
    }

    /// Generate only the local source's row of private refresh messages.
    pub fn refresh_row(&self) -> Result<Vec<Bytes>> {
        validate(self.threshold, self.party_count, self.party_index)?;
        let zero = vec![[0; N]; self.params.l];
        let row = Zeroizing::new(share_vector(
            &zero,
            self.threshold,
            self.party_count,
            &mut RandomCoefficients::new()?,
        )?);
        Ok(row.iter().map(|v| encode(v)).collect())
    }

    /// Apply one private contribution from every authenticated peer including self.
    /// Candidate key only. The driver must test all quorums before committing.
    pub fn apply_row(&self, inbox: Vec<Bytes>) -> Result<Self> {
        use subtle::ConstantTimeEq;
        if inbox.len() != self.party_count as usize {
            return Err(Error::MalformedMessage("missing refresh row"));
        }
        let mut next = Self::from_parts(
            self.params,
            self.threshold,
            self.party_count,
            self.party_index,
            self.public_key.clone(),
            self.s1.clone(),
        );
        for msg in inbox {
            let delta = decode(&msg, self.params.l)?;
            add_vectors(&mut next.s1, &delta)?;
        }
        if bool::from(self.s1.as_flattened().ct_eq(next.s1.as_flattened())) {
            return Err(Error::MalformedShare("unchanged share"));
        }
        Ok(next)
    }
}

impl PresignatureShare {
    /// Consume a preprocessor output for delivery to one signer.
    pub fn into_private_frame(self) -> Bytes {
        let mut buf = Zeroizing::new(Vec::with_capacity(
            34 + 4 * N * (self.w1.len() + self.y_share.len()),
        ));
        buf.extend(self.party_index.to_le_bytes());
        buf.extend(self.id);
        buf.extend_from_slice(&encode(&self.w1));
        buf.extend_from_slice(&encode(&self.y_share));
        buf
    }

    /// Parse a single-use preprocessor frame from a private socket.
    pub fn from_private_frame(key: &TalusKeyShare, frame: Bytes) -> Result<Self> {
        let p = key.params;
        let end = 34 + 4 * N * p.k;
        if frame.len() != end + 4 * N * p.l || frame[..2] != key.party_index.to_le_bytes() {
            return Err(Error::MalformedMessage("misrouted preprocessing"));
        }
        let w1 = decode(&frame[34..end], p.k)?;
        if w1
            .as_flattened()
            .iter()
            .any(|&x| x >= (Q - 1) / p.two_gamma2)
        {
            return Err(Error::MalformedMessage("invalid high bits"));
        }
        let mut y = decode(&frame[end..], p.l)?;
        Ok(Self {
            id: frame[2..34].try_into().unwrap(),
            params_tag: p.tag,
            threshold: key.threshold,
            party_count: key.party_count,
            party_index: key.party_index,
            w1: w1.to_vec(),
            y_share: std::mem::take(&mut *y),
        })
    }
}
