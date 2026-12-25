//! Outbound sockets only. The rendezvous copies bytes between two streams.
//! Each TLS endpoint authenticates exactly the expected peer certificate.
use super::Node;
use crate::{
    Result,
    mesh::{Channel, Mesh},
};
use rustls::{
    ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection, StreamOwned,
    crypto::aws_lc_rs::{self, kx_group::X25519MLKEM768},
    pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName},
    server::WebPkiClientVerifier,
};
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    net::{SocketAddr, TcpStream},
    sync::Arc,
    time::Duration,
};

const WAIT: Duration = Duration::from_secs(45);

impl Node {
    pub fn mesh(&self, relay: SocketAddr, sid: [u8; 16], lane: u8, ids: Vec<u8>) -> Result<Mesh> {
        let mut links = std::collections::BTreeMap::new();
        for peer in ids.iter().copied().filter(|id| *id != self.id) {
            links.insert(peer, self.connect(relay, sid, lane, peer)?);
        }
        Mesh::from_links(self.id, ids, links)
    }

    fn connect(&self, addr: SocketAddr, sid: [u8; 16], lane: u8, peer: u8) -> Result<Channel> {
        let client = self.id < peer;
        let route = Sha256::new()
            .chain_update(b"kc/relay/v1")
            .chain_update(self.group)
            .chain_update(sid)
            .chain_update([lane, self.id.min(peer), self.id.max(peer)])
            .finalize();
        let mut socket = TcpStream::connect_timeout(&addr, Duration::from_secs(8))?;
        socket.set_nodelay(true)?;
        socket.set_read_timeout(Some(WAIT))?;
        socket.set_write_timeout(Some(WAIT))?;
        socket.write_all(&route)?;
        socket.write_all(&[u8::from(client)])?;

        let mut provider = aws_lc_rs::default_provider();
        provider.kx_groups = vec![X25519MLKEM768];
        let provider = Arc::new(provider);
        let own = vec![CertificateDer::from(
            self.roster.peers[self.id as usize].cert.clone(),
        )];
        let key = PrivatePkcs8KeyDer::from(self.key.to_vec()).into();
        let expected = CertificateDer::from(self.roster.peers[peer as usize].cert.clone());
        let mut roots = RootCertStore::empty();
        roots.add(expected.clone())?;
        if client {
            let config = ClientConfig::builder_with_provider(provider)
                .with_protocol_versions(&[&rustls::version::TLS13])?
                .with_root_certificates(roots)
                .with_client_auth_cert(own, key)?;
            let name = ServerName::try_from(format!("role-{peer}.kuncipher.invalid"))?;
            let mut conn = ClientConnection::new(Arc::new(config), name)?;
            conn.complete_io(&mut socket)?;
            check(&conn, &expected)?;
            Ok(Box::new(StreamOwned::new(conn, socket)))
        } else {
            let verifier =
                WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider.clone())
                    .build()?;
            let config = ServerConfig::builder_with_provider(provider)
                .with_protocol_versions(&[&rustls::version::TLS13])?
                .with_client_cert_verifier(verifier)
                .with_single_cert(own, key)?;
            let mut conn = ServerConnection::new(Arc::new(config))?;
            conn.complete_io(&mut socket)?;
            check(&conn, &expected)?;
            Ok(Box::new(StreamOwned::new(conn, socket)))
        }
    }
}

fn check(conn: &rustls::CommonState, expected: &CertificateDer<'_>) -> Result<()> {
    if conn.is_handshaking()
        || conn.peer_certificates().and_then(|s| s.first()) != Some(expected)
        || conn.protocol_version() != Some(rustls::ProtocolVersion::TLSv1_3)
        || conn.negotiated_key_exchange_group().map(|g| g.name()) != Some(X25519MLKEM768.name())
    {
        return Err("TLS identity or negotiation mismatch".into());
    }
    Ok(())
}
