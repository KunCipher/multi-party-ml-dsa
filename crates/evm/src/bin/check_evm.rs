#![forbid(unsafe_code)]
use clap::Parser;
#[derive(Parser)]
struct Args {
    /// Also query the configured public networks using read-only RPCs.
    #[arg(long)]
    rpc: bool,
}
fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let value = serde_json::from_reader(std::io::stdin().lock())?;
    println!(
        "{}",
        serde_json::to_string_pretty(&kuncipher_evm::check(&value, args.rpc)?)?
    );
    Ok(())
}
