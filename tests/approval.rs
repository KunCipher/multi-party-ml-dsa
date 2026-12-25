use multi_party_ml_dsa::{
    ApprovalPolicy, Generate, Keypair, Request, Signer, SigningKey, verify_detached,
};

const REQUEST: Request<'static> = Request {
    id: [1; 32],
    action: b"test:approve",
};

#[test]
fn independent_approvals_bind_roles_request_and_action() {
    let device = SigningKey::generate();
    let service = SigningKey::generate();
    let policy = ApprovalPolicy::new(device.verifying_key(), service.verifying_key()).unwrap();
    let a = policy.approve(&device, &REQUEST).unwrap().encode();
    let b = policy.approve(&service, &REQUEST).unwrap().encode();
    policy.verify(&REQUEST, &a, &b).unwrap();
    assert!(policy.verify(&REQUEST, &a, &[]).is_err());
    assert!(policy.verify(&REQUEST, &a, &a).is_err());
    assert!(policy.verify(&REQUEST, &b, &a).is_err());
    let changed_id = Request {
        id: [2; 32],
        ..REQUEST
    };
    let changed_action = Request {
        action: b"test:reject",
        ..REQUEST
    };
    assert!(policy.verify(&changed_id, &a, &b).is_err());
    assert!(policy.verify(&changed_action, &a, &b).is_err());
    let reversed = ApprovalPolicy::new(service.verifying_key(), device.verifying_key()).unwrap();
    assert!(reversed.verify(&REQUEST, &b, &a).is_err());
}

#[test]
fn reject_repeated_and_unregistered_keys() {
    let device = SigningKey::generate();
    assert!(ApprovalPolicy::new(device.verifying_key(), device.verifying_key()).is_err());
    let service = SigningKey::generate();
    let policy = ApprovalPolicy::new(device.verifying_key(), service.verifying_key()).unwrap();
    assert!(policy.approve(&SigningKey::generate(), &REQUEST).is_err());
}

#[test]
fn detached_signature_round_trip_and_invalid_inputs() {
    let sk = SigningKey::generate();
    let pk = sk.verifying_key().encode();
    let mut sig = sk.try_sign(b"hello").unwrap().encode();
    assert_eq!((pk.len(), sig.len()), (1952, 3309));
    verify_detached(&pk, b"hello", &sig).unwrap();
    assert!(verify_detached(&pk, b"other", &sig).is_err());
    assert!(verify_detached(&pk[..1951], b"hello", &sig).is_err());
    assert!(verify_detached(&pk, b"hello", &sig[..3308]).is_err());
    sig[123] ^= 1;
    assert!(verify_detached(&pk, b"hello", &sig).is_err());
}
