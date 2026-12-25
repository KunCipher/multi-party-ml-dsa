//! Two temporary keys in one process for illustration only.
use multi_party_ml_dsa::{ApprovalPolicy, Generate, Keypair, Request, SigningKey};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let device = SigningKey::try_generate()?;
    let service = SigningKey::try_generate()?;
    let policy = ApprovalPolicy::new(device.verifying_key(), service.verifying_key())?;
    let request = Request {
        id: [42; 32], // Example only. Real applications must allocate unique IDs.
        action: b"example:approve-research-build-1",
    };
    let first = policy.approve(&device, &request)?.encode();
    let second = policy.approve(&service, &request)?.encode();
    policy.verify(&request, &first, &second)?;
    println!(
        "Verified two independent ML-DSA-65 approvals ({} bytes each).",
        first.len()
    );
    Ok(())
}
