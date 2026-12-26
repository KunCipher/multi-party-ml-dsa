//! Edgenet's SIMD-0759 typed signer and a single System Program transfer.
#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
use solana_address::Address;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn derive(key: &[u8]) -> Result<([u8; 32], u8)> {
    if key.len() != 1312 {
        return Err("expected a raw ML-DSA-44 public key".into());
    }
    let digest = Sha256::digest(key);
    let (address, bump) =
        Address::try_find_program_address(&[b"typed-signer", &[1], &digest], &Address::default())
            .ok_or("no typed address")?;
    Ok((address.to_bytes(), bump))
}

pub fn transfer(message: &[u8], sender: &[u8; 32]) -> Result<()> {
    // One writable signer, one writable destination, one read-only program.
    // Fixed budget of 10,000 compute units and 32 KiB of loaded data.
    if message.len() != 164
        || message[..8] != [130, 1, 0, 1, 12, 0, 0, 0]
        || message[40..42] != [1, 3]
        || message[42..74] != *sender
        || message[74..106] == *sender
        || message[74..106] == [0; 32]
        || message[106..138] != [0; 32]
        || message[138..142] != 10_000u32.to_le_bytes()
        || message[142..146] != 32_768u32.to_le_bytes()
        || message[146..156] != [2, 2, 12, 0, 0, 1, 2, 0, 0, 0]
    {
        return Err("expected a single Solana v2 transfer from this group".into());
    }
    let lamports = u64::from_le_bytes(message[156..164].try_into()?);
    if !(1..=10_000_000).contains(&lamports) {
        return Err("outside the demo payment range".into());
    }
    Ok(())
}

pub fn txid(message: &[u8]) -> String {
    let mut state = blake3::Hasher::new();
    state.update(b"solana-tx-message-v1");
    state.update(message);
    state.finalize().to_hex().to_string()
}

/// Verify the complete single-signer packet, including the typed-signer proof.
pub fn verify_packet(packet: &[u8]) -> Result<String> {
    if packet.len() != 164 + 2 + 1312 + 2420 {
        return Err("invalid v2 packet size".into());
    }
    let (message, proof) = packet.split_at(164);
    let (key, signature) = proof[2..].split_at(1312);
    let (address, bump) = derive(key)?;
    if proof[..2] != [1, bump] {
        return Err("unexpected signer type or address bump".into());
    }
    transfer(message, &address)?;
    multi_party_ml_dsa::threshold::verify_with_context(key, message, &address, signature)?;
    Ok(txid(message))
}

/// Encode the single-instruction Edgenet transfer accepted by this wallet.
pub fn message(
    sender: &[u8; 32],
    recipient: &[u8; 32],
    lamports: u64,
    recent: &[u8; 32],
) -> Result<Vec<u8>> {
    let mut data = vec![130, 1, 0, 1, 12, 0, 0, 0];
    data.extend(recent);
    data.extend([1, 3]);
    data.extend(sender);
    data.extend(recipient);
    data.extend([0; 32]);
    data.extend(10_000u32.to_le_bytes());
    data.extend(32_768u32.to_le_bytes());
    data.extend([2, 2, 12, 0, 0, 1, 2, 0, 0, 0]);
    data.extend(lamports.to_le_bytes());
    transfer(&data, sender)?;
    Ok(data)
}
