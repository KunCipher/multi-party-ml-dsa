use super::*;
use crate::{mesh::Mesh, store::Store};
use serde_json::{Value, json};
use std::{fs::File, net::SocketAddr};

#[derive(Serialize, Deserialize, Clone, PartialEq)]
struct Generation {
    current: String,
    epoch: u64,
    pk: Vec<u8>,
}

#[derive(Serialize, Deserialize, Default)]
struct Journal {
    active: Option<Generation>,
    pending: Option<Generation>,
    retire: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Vote {
    committed: bool,
    candidate: Option<Generation>,
}

impl Node {
    fn checkpoint(&self, j: &Journal) -> Result<()> {
        let tmp = self.home.join(format!("{}.tmp", token()));
        store::create(&tmp, &serde_json::to_vec(j)?)?;
        fs::rename(tmp, self.home.join("generation.json"))?;
        File::open(&self.home)?.sync_all()?;
        Ok(())
    }

    fn discard(&self, id: &str) -> Result<()> {
        if !crate::valid_id(id) {
            return Err("invalid stored generation".into());
        }
        let path = self.home.join("shares").join(format!("{id}.share"));
        if path.try_exists()? {
            fs::remove_file(path)?;
            File::open(self.home.join("shares"))?.sync_all()?;
        }
        Ok(())
    }

    fn retire(&self, j: &mut Journal) -> Result<()> {
        if let Some(id) = j.retire.take() {
            if j.active.as_ref().is_some_and(|a| a.current == id) {
                return Err("bad retirement marker".into());
            }
            self.discard(&id)?;
            self.checkpoint(j)?;
        }
        Ok(())
    }

    fn commit(&self, j: &mut Journal) -> Result<()> {
        let next = j.pending.take().ok_or("not staged")?;
        j.retire = j.active.replace(next).map(|a| a.current);
        self.checkpoint(j)?;
        self.retire(j)
    }

    fn seal_run(&self, run: &str) -> Result<()> {
        store::create(&self.home.join(format!("{run}.used")), b"1")
            .map_err(|e| format!("cannot reserve session (already used or unwritable): {e}").into())
    }

    fn open_mesh(
        &self,
        relay: SocketAddr,
        sid: [u8; 16],
        lane: u8,
        roles: Vec<u8>,
    ) -> Result<Mesh> {
        let mut net = self.mesh(relay, sid, lane, roles)?;
        net.bind_session(sid, lane)?;
        Ok(net)
    }

    // A prepared record must still be decryptable before casting a recovery vote.
    fn check_candidate(&self, next: &Generation) -> Result<()> {
        if !crate::valid_id(&next.current) || next.pk.len() != 1312 {
            return Err("invalid generation record".into());
        }
        if self.id < self.roster.n {
            let local = Store::open(
                &self.home.join("shares"),
                &self.home.join("unlock.key"),
                self.id,
                false,
            )?;
            let plan = Plan {
                run: token(),
                op: Op::Sign,
                backend: self.roster.backend,
                t: self.roster.t,
                n: self.roster.n,
                epoch: next.epoch,
                current: next.current.clone(),
                pk: next.pk.clone(),
                ids: vec![],
                msg: vec![],
                edgenet: false,
            };
            local.load(&plan)?;
        }
        Ok(())
    }

    // Resume only the public decision. Never resume a nonce or signing round.
    // All roles must reconnect, including any already committed nodes.
    fn recover(
        &self,
        relay: SocketAddr,
        run: &str,
        sid: [u8; 16],
        j: &mut Journal,
    ) -> Result<Value> {
        if j.pending.as_ref().is_some_and(|g| g.current != run) {
            return Err("unrelated pending generation".into());
        }
        let completed = j.active.as_ref().filter(|g| g.current == run);
        let candidate = completed.or(j.pending.as_ref()).cloned();
        if !self.home.join(format!("{run}.used")).try_exists()? {
            self.seal_run(run)?;
        }
        let roles = (0..self.roster.peers.len() as u8).collect();
        let mut net = self.open_mesh(relay, sid, 2, roles)?;
        if let Some(ref next) = candidate {
            self.check_candidate(next)?;
        }
        let votes = net.broadcast(Vote {
            committed: completed.is_some(),
            candidate: candidate.clone(),
        })?;
        net.agree(&serde_json::to_vec(&votes)?)?;
        let all_ready = votes
            .iter()
            .all(|v| v.candidate.is_some() && v.candidate == candidate);
        if all_ready {
            if j.pending.is_some() {
                self.commit(j)?;
            }
        } else if votes.iter().any(|v| v.committed) {
            return Err("inconsistent committed state; manual investigation required".into());
        } else {
            j.pending = None;
            self.checkpoint(j)?;
            self.discard(run)?;
        }
        net.agree(&serde_json::to_vec(&j.active)?)?;
        Ok(json!({"committed":all_ready,"active":j.active}))
    }

    pub(super) fn execute(
        &self,
        relay: SocketAddr,
        run: &str,
        args: &[String],
        msg: Vec<u8>,
    ) -> Result<Value> {
        let lock = File::open(&self.home)?;
        lock.try_lock()?;
        let journal = self.home.join("generation.json");
        let mut j: Journal = if journal.try_exists()? {
            serde_json::from_slice(&fs::read(&journal)?)?
        } else {
            Journal::default()
        };
        self.retire(&mut j)?;
        let sid = u128::from_str_radix(run, 16)?.to_be_bytes();
        if args[0] == "recover" && args.len() == 1 {
            return self.recover(relay, run, sid, &mut j);
        }
        if j.pending.is_some() {
            return Err("unresolved generation; run recover before continuing".into());
        }
        let op = match args[0].as_str() {
            "keygen" if args.len() == 1 && j.active.is_none() => Op::Keygen,
            "sign" | "edgenet" if args.len() == 3 => Op::Sign,
            "refresh" if args.len() == 2 => Op::Refresh,
            _ => return Err("invalid operation or existing wallet".into()),
        };
        let mut plan = Plan {
            run: run.to_owned(),
            op,
            backend: self.roster.backend,
            t: self.roster.t,
            n: self.roster.n,
            epoch: 0,
            current: String::new(),
            pk: vec![],
            msg,
            ids: (0..self.roster.n).collect(),
            edgenet: args[0] == "edgenet",
        };
        if op != Op::Keygen {
            let active = j.active.as_ref().ok_or("wallet not initialized")?;
            if active.epoch != args[1].parse::<u64>()? {
                return Err("stale epoch".into());
            }
            plan.pk.clone_from(&active.pk);
            plan.current.clone_from(&active.current);
            plan.epoch = active.epoch;
        }
        if op == Op::Sign {
            plan.ids = args[2]
                .split(',')
                .map(str::parse)
                .collect::<std::result::Result<Vec<u8>, _>>()?;
            plan.ids.sort_unstable();
        }
        let roles = plan.validate()?;
        if !roles.contains(&self.id) {
            return Err("role not selected".into());
        }
        plan.context()?;
        self.seal_run(run)?;
        let store = if self.id < plan.n {
            let home = self.home.join("shares");
            if !home.try_exists()? {
                fs::DirBuilder::new().mode(0o700).create(&home)?;
            }
            Some(Store::open(
                &home,
                &self.home.join("unlock.key"),
                self.id,
                op == Op::Keygen,
            )?)
        } else {
            None
        };
        let mut net = self.open_mesh(relay, sid, 0, roles)?;
        net.agree(&Sha256::digest(serde_json::to_vec(&plan)?))?;
        let result = crate::operate(&plan, &mut net, store.as_ref(), |_, n| {
            self.mesh(relay, sid, 1, (0..n).collect())
        })?;
        drop(store);
        if op != Op::Sign {
            let staged = Generation {
                current: run.to_owned(),
                epoch: plan.output_epoch()?,
                pk: serde_json::from_value(result["pk"].clone())?,
            };
            self.check_candidate(&staged)?;
            j.pending = Some(staged);
            self.checkpoint(&j)?;
        }
        net.agree(&serde_json::to_vec(&result)?)?;
        if op != Op::Sign {
            self.commit(&mut j)?;
            net.agree(&serde_json::to_vec(&j.active)?)?;
        }
        Ok(result)
    }
}
