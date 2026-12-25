//! One participant per OS process. Only public results go to stdout.
#![forbid(unsafe_code)]
#[path = "../../crates/protocol/src/mesh.rs"]
pub mod mesh;
#[path = "../../crates/protocol/src/mithril.rs"]
mod mithril;
use mithril::{keygen, sign};
mod solana;
use mesh::Mesh;
use std::{
    env,
    io::{self, Read, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    if args.len() == 2 && args[1] == "--verify-edgenet" {
        let mut packet = Vec::new();
        io::stdin().take(3899).read_to_end(&mut packet)?;
        println!("{}", solana::verify_packet(&packet)?);
        return Ok(());
    }
    if args.len() == 2 && args[1] == "--derive" {
        let mut pk = Vec::new();
        io::stdin().take(1313).read_to_end(&mut pk)?;
        let (address, bump) = solana::derive(&pk)?;
        println!("{}", serde_json::json!({"address":address,"bump":bump}));
        return Ok(());
    }
    let edgenet = args.len() == 6 && args[5] == "--edgenet";
    let announce = edgenet || args.len() == 6 && args[5] == "--announce";
    if args.len() != 5 && !announce {
        return Err(
            "usage: party SOCKET_DIR ID N ACTIVE_IDS_CSV [--announce|--edgenet] < message".into(),
        );
    }
    let me = args[2].parse::<u8>()?;
    let n = args[3].parse::<u8>()?;
    let mut active = args[4]
        .split(',')
        .map(str::parse::<u8>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    active.sort_unstable();
    if !(2..=6).contains(&n)
        || me >= n
        || !(2..=n as usize).contains(&active.len())
        || active.windows(2).any(|p| p[0] == p[1])
        || active.iter().any(|&id| id >= n)
    {
        return Err("invalid group".into());
    }
    let mut mesh = Mesh::connect(Path::new(&args[1]), me, n)?;
    mesh.agree(&active)?;
    let (group, mut party) = keygen(&mut mesh, active.len() as u8, n)?;
    if announce {
        // Expose only the agreed public key before the caller constructs a payment.
        println!("{}", serde_json::to_string(group.public_key().as_slice())?);
        io::stdout().flush()?;
    }
    let mut msg = Vec::new();
    io::stdin().take(65537).read_to_end(&mut msg)?;
    if msg.len() > 65536 {
        return Err("message too large".into());
    }
    let context = if edgenet {
        let (address, _) = solana::derive(group.public_key())?;
        solana::transfer(&msg, &address)?;
        address.to_vec()
    } else {
        Vec::new()
    };
    mesh.retain(active);
    let sig = if mesh.ids.contains(&me) {
        Some(sign(&mut mesh, &group, &mut party, &msg, &context)?)
    } else {
        None
    };
    let txid = edgenet.then(|| solana::txid(&msg));
    println!(
        "{}",
        serde_json::json!({"id":me,"pk":group.public_key().as_slice(),"signature":sig,"txid":txid})
    );
    Ok(())
}
