//! Ordered peer exchanges over Unix sockets or authenticated network streams.
#![forbid(unsafe_code)]
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub mod round;
use round::{Buffer, Message, Round};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Read, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::Path,
    thread,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

const WAIT: Duration = Duration::from_secs(30);

pub trait Link: Read + Write {}
impl<S: Read + Write> Link for S {}
pub type Channel = Box<dyn Link>;

pub struct Mesh {
    pub me: u8,
    pub ids: Vec<u8>,
    links: BTreeMap<u8, Channel>,
    step: u32,
    session: [u8; 16],
    lane: u8,
}

impl Mesh {
    pub fn connect(root: &Path, me: u8, n: u8) -> Result<Self> {
        Self::connect_ids(root, me, (0..n).collect())
    }

    pub fn connect_ids(root: &Path, me: u8, ids: Vec<u8>) -> Result<Self> {
        if !ids.contains(&me) || ids.windows(2).any(|p| p[0] >= p[1]) {
            return Err("invalid peer set".into());
        }
        if fs::metadata(root)?.permissions().mode() & 0o077 != 0 {
            return Err("IPC directory must be private".into());
        }
        let mut links = BTreeMap::new();
        let end = Instant::now() + WAIT;
        for peer in ids.iter().copied().filter(|&i| i != me) {
            let path = root.join(format!("{}-{}", me.min(peer), me.max(peer)));
            let s = if me < peer {
                let listener = UnixListener::bind(&path)?;
                listener.set_nonblocking(true)?;
                loop {
                    match listener.accept() {
                        Ok((s, _)) => break s,
                        Err(e) if e.kind() == ErrorKind::WouldBlock && Instant::now() < end => {
                            thread::sleep(Duration::from_millis(10))
                        }
                        Err(e) => return Err(e.into()),
                    }
                }
            } else {
                loop {
                    match UnixStream::connect(&path) {
                        Ok(s) => break s,
                        Err(e)
                            if matches!(
                                e.kind(),
                                ErrorKind::NotFound | ErrorKind::ConnectionRefused
                            ) && Instant::now() < end =>
                        {
                            thread::sleep(Duration::from_millis(10))
                        }
                        Err(e) => return Err(e.into()),
                    }
                }
            };
            s.set_nonblocking(false)?;
            s.set_read_timeout(Some(WAIT))?;
            s.set_write_timeout(Some(WAIT))?;
            links.insert(peer, Box::new(s) as Channel);
        }
        Self::from_links(me, ids, links)
    }

    pub fn from_links(me: u8, ids: Vec<u8>, links: BTreeMap<u8, Channel>) -> Result<Self> {
        if !ids.contains(&me)
            || ids.windows(2).any(|w| w[0] >= w[1])
            || links
                .keys()
                .copied()
                .ne(ids.iter().copied().filter(|id| *id != me))
        {
            return Err("channel roster mismatch".into());
        }
        Ok(Self {
            me,
            ids,
            links,
            step: 0,
            session: [0; 16],
            lane: 0,
        })
    }

    pub fn bind_session(&mut self, session: [u8; 16], lane: u8) -> Result<()> {
        if self.step != 0 {
            return Err("round already started".into());
        }
        self.session = session;
        self.lane = lane;
        Ok(())
    }

    // A total order on pairs prevents circular waits with large broadcasts.
    pub fn exchange(&mut self, mut payload: impl FnMut(u8) -> Buffer) -> Result<Vec<Buffer>> {
        self.step = self.step.checked_add(1).ok_or("round overflow")?;
        let mut round = Round::new(self.session, self.lane, self.step, self.me, &self.ids)?;
        for &id in &self.ids {
            let message = round.outgoing(id, payload(id))?;
            if id == self.me {
                round.handle_incoming(id, message)?;
                continue;
            }
            let stream = self.links.get_mut(&id).ok_or("unknown peer")?;
            let send = |s: &mut Channel| -> Result<()> {
                s.write_all(&message.header()?)?;
                s.write_all(&message.payload)?;
                s.flush()?;
                Ok(())
            };
            if self.me < id {
                send(stream)?;
            }
            round.handle_incoming(id, Message::read(stream)?)?;
            if self.me > id {
                send(stream)?;
            }
        }
        round.finish()
    }

    pub fn bytes(&mut self, payload: &[u8]) -> Result<Vec<Vec<u8>>> {
        Ok(self
            .exchange(|_| Zeroizing::new(payload.to_vec()))?
            .into_iter()
            .map(|b| b.to_vec())
            .collect())
    }

    pub fn broadcast<T: Serialize + DeserializeOwned>(&mut self, value: T) -> Result<Vec<T>> {
        self.bytes(&serde_json::to_vec(&value)?)?
            .iter()
            .map(|b| Ok(serde_json::from_slice(b)?))
            .collect()
    }

    pub fn agree(&mut self, value: &[u8]) -> Result<()> {
        if self.bytes(value)?.iter().any(|v| v != value) {
            return Err("peers disagree".into());
        }
        Ok(())
    }

    pub fn retain(&mut self, active: Vec<u8>) {
        self.links.retain(|id, _| active.contains(id));
        self.ids = active;
    }
}
