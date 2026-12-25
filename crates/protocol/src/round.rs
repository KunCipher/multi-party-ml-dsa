//! One protocol round. The transport authenticates the sender and protects
//! confidentiality. These fields detect misrouting, not impersonation.
use super::Result;
use std::collections::BTreeMap;
use zeroize::Zeroizing;

pub type Buffer = Zeroizing<Vec<u8>>;
pub const MAX: usize = 2 * 1024 * 1024;
pub const HEADER: usize = 27;

pub struct Message {
    pub session: [u8; 16],
    pub lane: u8,
    pub round: u32,
    pub from: u8,
    pub to: u8,
    pub payload: Buffer,
}

impl Message {
    pub fn header(&self) -> Result<[u8; HEADER]> {
        if self.payload.len() > MAX {
            return Err("frame too large".into());
        }
        let mut h = [0u8; HEADER];
        h[..16].copy_from_slice(&self.session);
        h[16] = self.lane;
        h[17..21].copy_from_slice(&self.round.to_be_bytes());
        h[21] = self.from;
        h[22] = self.to;
        h[23..].copy_from_slice(&(self.payload.len() as u32).to_be_bytes());
        Ok(h)
    }
    pub fn read(input: &mut impl std::io::Read) -> Result<Self> {
        let mut h = [0u8; HEADER];
        input.read_exact(&mut h)?;
        let len = u32::from_be_bytes(h[23..].try_into()?) as usize;
        if len > MAX {
            return Err("frame too large".into());
        }
        let mut payload = Zeroizing::new(vec![0u8; len]);
        input.read_exact(&mut payload)?;
        Ok(Self {
            session: h[..16].try_into()?,
            lane: h[16],
            round: u32::from_be_bytes(h[17..21].try_into()?),
            from: h[21],
            to: h[22],
            payload,
        })
    }
}

pub struct Round<'a> {
    session: [u8; 16],
    lane: u8,
    step: u32,
    me: u8,
    peers: &'a [u8],
    inbox: BTreeMap<u8, Buffer>,
}
impl<'a> Round<'a> {
    pub fn new(session: [u8; 16], lane: u8, step: u32, me: u8, peers: &'a [u8]) -> Result<Self> {
        if !peers.contains(&me) || peers.windows(2).any(|w| w[0] >= w[1]) {
            return Err("invalid round roster".into());
        }
        Ok(Self {
            session,
            lane,
            step,
            me,
            peers,
            inbox: BTreeMap::new(),
        })
    }
    pub fn current_round(&self) -> u32 {
        self.step
    }
    pub fn outgoing(&self, to: u8, payload: Buffer) -> Result<Message> {
        if !self.peers.contains(&to) || payload.len() > MAX {
            return Err("invalid destination or length".into());
        }
        Ok(Message {
            session: self.session,
            lane: self.lane,
            round: self.step,
            from: self.me,
            to,
            payload,
        })
    }
    pub fn handle_incoming(&mut self, peer: u8, m: Message) -> Result<()> {
        if m.session != self.session
            || m.lane != self.lane
            || m.round != self.step
            || m.from != peer
            || m.to != self.me
            || !self.peers.contains(&peer)
            || self.inbox.contains_key(&peer)
            || m.payload.len() > MAX
        {
            return Err("duplicate or misrouted round message".into());
        }
        self.inbox.insert(peer, m.payload);
        Ok(())
    }
    pub fn is_finished(&self) -> bool {
        self.inbox.len() == self.peers.len()
    }
    pub fn finish(self) -> Result<Vec<Buffer>> {
        if !self.is_finished() {
            return Err("incomplete round".into());
        }
        Ok(self.inbox.into_values().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_duplicates_spoofed_senders_and_stale_frames() -> Result<()> {
        let peers = &[0, 2];
        let mut r = Round::new([0; 16], 0, 2, 0, peers)?;
        for (sid, lane, step, peer, to) in [
            (1, 0, 2, 2, 0),
            (0, 1, 2, 2, 0),
            (0, 0, 1, 2, 0),
            (0, 0, 2, 0, 0),
            (0, 0, 2, 2, 2),
        ] {
            let other = Round::new([sid; 16], lane, step, peer, peers)?;
            assert!(
                r.handle_incoming(2, other.outgoing(to, Buffer::default())?)
                    .is_err()
            );
        }
        r.handle_incoming(0, r.outgoing(0, Buffer::default())?)?;
        assert!(
            r.handle_incoming(0, r.outgoing(0, Buffer::default())?)
                .is_err()
        );
        assert!(r.finish().is_err());
        Ok(())
    }
}
