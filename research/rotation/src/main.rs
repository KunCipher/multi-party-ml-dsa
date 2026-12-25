//! One disposable wallet. Only expose its public key and signed transfers.
#![forbid(unsafe_code)]
use kuncipher_refresh_lab::{Lab, Result, solana};
use serde_json::json;
use std::io::{Read, Write};

fn main() -> Result<()> {
    let n = std::env::args()
        .nth(1)
        .ok_or("expected party count")?
        .parse::<usize>()?;
    let mut wallet = Lab::new(2, n)?;
    let (address, _) = solana::derive(wallet.public_key())?;
    println!("{}", json!({"address":address,"pk":wallet.public_key()}));
    std::io::stdout().flush()?;
    for epoch in 0..=1 {
        let mut message = [0; 164];
        std::io::stdin().read_exact(&mut message)?;
        solana::transfer(&message, &address)?;
        if epoch == 1 {
            wallet.refresh(0)?;
        }
        let ids = [0, if epoch == 0 { 1 } else { n - 1 }];
        let packet = wallet.packet(epoch, &ids, &message)?;
        println!(
            "{}",
            json!({"epoch":wallet.epoch(),"signers":ids,"packet":packet,
            "txid":solana::txid(&message)})
        );
        std::io::stdout().flush()?;
    }
    Ok(())
}
