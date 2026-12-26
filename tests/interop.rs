//! Bidirectional FIPS 204 checks using a separate Rust implementation.
use fips204::{
    ml_dsa_44, ml_dsa_65,
    traits::{SerDes, Signer as _, Verifier},
};
use multi_party_ml_dsa::{Generate, Keypair, Signer, SigningKey, threshold, verify_detached};

#[test]
fn independent_ml_dsa_65() {
    let msg = b"KunCipher ML-DSA-65\0interop\xff";
    let sk = SigningKey::generate();
    let pk = ml_dsa_65::PublicKey::try_from_bytes(
        sk.verifying_key().encode().as_slice().try_into().unwrap(),
    )
    .unwrap();
    let sig = sk.try_sign(msg).unwrap().encode();
    assert!(pk.verify(msg, sig.as_slice().try_into().unwrap(), &[]));
    let (pk, sk) = ml_dsa_65::try_keygen().unwrap();
    verify_detached(&pk.into_bytes(), msg, &sk.try_sign(msg, &[]).unwrap()).unwrap();
}
#[test]
fn independent_joint_verification() -> Result<(), threshold::Error> {
    let msg = b"KunCipher ML-DSA-44\0interop\xff";
    for (t, n) in [(2, 2), (2, 3), (3, 5)] {
        let (g, mut participants) = threshold::Group::simulate(t, n)?;
        let mut selected = participants.iter_mut().take(t.into()).collect::<Vec<_>>();
        let signature = g.sign_local(&mut selected, msg)?;
        let pk =
            ml_dsa_44::PublicKey::try_from_bytes(g.public_key().as_slice().try_into().unwrap())
                .unwrap();
        assert!(pk.verify(msg, signature.as_slice().try_into().unwrap(), &[]));
        let (pk, sk) = ml_dsa_44::try_keygen().unwrap();
        threshold::verify(&pk.into_bytes(), msg, &sk.try_sign(msg, &[]).unwrap())?;
    }
    Ok(())
}
