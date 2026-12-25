use multi_party_ml_dsa::{Generate, Keypair, Signer, SigningKey, threshold, verify_detached};
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn exchange(algorithm: &str, pk: &[u8], sig: &[u8], msg: &[u8]) -> Vec<u8> {
    let mut node = Command::new("node")
        .args(["tests/interop.mjs", algorithm])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = node.stdin.take().unwrap();
    for bytes in [pk, sig, msg] {
        stdin.write_all(bytes).unwrap();
    }
    drop(stdin);
    let result = node.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout.len(), pk.len() + sig.len());
    result.stdout
}

#[test]
#[ignore = "requires Node.js with ML-DSA and raw-public import/export"]
fn node_openssl_bidirectional() {
    let msg = b"KunCipher ML-DSA-65\0interop\xff";
    let sk = SigningKey::generate();
    let out = exchange(
        "ml-dsa-65",
        &sk.verifying_key().encode(),
        &sk.try_sign(msg).unwrap().encode(),
        msg,
    );
    let (pk, sig) = out.split_at(1952);
    verify_detached(pk, msg, sig).unwrap();
}

#[test]
#[ignore = "requires Node.js with ML-DSA and raw-public import/export"]
fn openssl_accepts_joint_signatures() -> Result<(), threshold::Error> {
    let msg = b"KunCipher ML-DSA-44\0interop\xff";
    for (t, n) in [(2, 2), (2, 3), (3, 5)] {
        let (g, mut participants) = threshold::Group::simulate(t, n)?;
        let mut selected = participants.iter_mut().take(t.into()).collect::<Vec<_>>();
        let signature = g.sign_local(&mut selected, msg)?;
        let out = exchange("ml-dsa-44", g.public_key(), &signature, msg);
        let (pk, sig) = out.split_at(1312);
        threshold::verify(pk, msg, sig)?;
    }
    Ok(())
}
