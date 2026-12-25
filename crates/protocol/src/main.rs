#![forbid(unsafe_code)]
use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("net") {
        return kuncipher_protocol::network::cli(&a[2..]);
    }
    let store = match a.len() {
        3 => None,
        5 => Some((Path::new(&a[3]), Path::new(&a[4]))),
        _ => return Err("usage: kc-party SESSION ROLE [STORE UNLOCK_FILE]".into()),
    };
    println!(
        "{}",
        kuncipher_protocol::execute(Path::new(&a[1]), a[2].parse()?, store)?
    );
    Ok(())
}
