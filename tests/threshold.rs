use multi_party_ml_dsa::threshold::{Error, Group, verify};

const MSG: &[u8] = b"KunCipher\0joint\xff";

#[test]
fn two_of_two() -> Result<(), Error> {
    let (group, mut parties) = Group::simulate(2, 2)?;
    let [device, server] = parties.as_mut_slice() else {
        unreachable!()
    };
    assert!(group.sign_local(&mut [device], MSG).is_err());
    let mut sig = group.sign_local(&mut [server, device], MSG)?;
    assert_eq!((group.public_key().len(), sig.len()), (1312, 2420));
    verify(group.public_key(), MSG, &sig)?;
    assert!(verify(group.public_key(), b"changed", &sig).is_err());
    assert!(verify(group.public_key(), MSG, &sig[..2419]).is_err());
    sig[6] ^= 1;
    assert!(verify(group.public_key(), MSG, &sig).is_err());
    Ok(())
}

#[test]
fn any_two_of_three_same_public_key() -> Result<(), Error> {
    let (g, mut parties) = Group::simulate(2, 3)?;
    let [a, b, c] = parties.as_mut_slice() else {
        unreachable!()
    };
    let sig = g.sign_local(&mut [a, b], MSG)?;
    verify(g.public_key(), MSG, &sig)?;
    let sig = g.sign_local(&mut [c, a], MSG)?;
    verify(g.public_key(), MSG, &sig)?;
    let sig = g.sign_local(&mut [b, c], MSG)?;
    verify(g.public_key(), MSG, &sig)?;
    Ok(())
}

#[test]
fn full_quorum_and_nonconsecutive_subsets() -> Result<(), Error> {
    for (n, ids) in [(3, vec![0, 1, 2]), (5, vec![0, 2, 4]), (6, vec![1, 5])] {
        let (group, parties) = Group::simulate(ids.len() as u8, n)?;
        let mut selected: Vec<_> = parties
            .into_iter()
            .filter(|p| ids.contains(&p.id()))
            .collect();
        let sig = group.sign_local(&mut selected.iter_mut().collect::<Vec<_>>(), MSG)?;
        verify(group.public_key(), MSG, &sig)?;
    }
    Ok(())
}

#[test]
fn reject_invalid_participants_and_reused_attempts() -> Result<(), Error> {
    for (t, n) in [(0, 0), (1, 2), (3, 2), (2, 7), (255, 255)] {
        assert!(Group::simulate(t, n).is_err());
    }
    let (g, mut parties) = Group::simulate(2, 3)?;
    let (other, mut strangers) = Group::simulate(2, 3)?;
    for ids in [&[0, 0][..], &[1, 3], &[2], &[0, 1, 2]] {
        assert!(g.start(ids, MSG).is_err());
    }
    let a = g.start(&[2, 0], MSG)?;
    assert_eq!(a.ids(), &[0, 2]);
    assert!(strangers[0].commit(&a).is_err());
    assert!(parties[1].commit(&a).is_err());
    drop(parties[0].commit(&a)?);
    assert!(matches!(parties[0].commit(&a), Err(Error::SessionReplay)));
    let [x, y, _] = parties.as_mut_slice() else {
        unreachable!()
    };
    let sig = g.sign_local(&mut [x, y], MSG)?;
    assert!(verify(other.public_key(), MSG, &sig).is_err());
    Ok(())
}

#[test]
fn each_signer_checks_broadcasts() -> Result<(), Error> {
    let (g, mut parties) = Group::simulate(2, 2)?;
    let [x, y] = parties.as_mut_slice() else {
        unreachable!()
    };
    let a = g.start(&[0, 1], MSG)?;
    let (p, h0) = x.commit(&a)?;
    let (q, h1) = y.commit(&a)?;
    let (p, r0) = p.reveal(&[h0, h1])?;
    let (q, mut r1) = q.reveal(&[h0, h1])?;
    assert!(q.respond(&[]).is_err());
    r1[10] ^= 1;
    assert!(p.respond(&[r0, r1]).is_err());
    Ok(())
}

#[test]
#[ignore = "full parameter sweep, run in release mode"]
fn all_fifteen_thresholds() -> Result<(), Error> {
    let mut checked = 0;
    for n in 2..=6 {
        for t in 2..=n {
            let (g, mut parties) = Group::simulate(t, n)?;
            for mask in (1u8..(1u8 << n)).filter(|m| m.count_ones() == u32::from(t)) {
                let mut active = parties
                    .iter_mut()
                    .rev()
                    .filter(|p| mask & (1 << p.id()) != 0)
                    .collect::<Vec<_>>();
                let sig = g.sign_local(&mut active, MSG)?;
                verify(g.public_key(), MSG, &sig)?;
                checked += 1;
            }
            println!("Verified all signer sets for {t}/{n}");
        }
    }
    assert_eq!(checked, 99);
    Ok(())
}

#[test]
fn reject_mixed_session_responses() -> Result<(), Error> {
    let (group, mut parties) = Group::simulate(2, 2)?;
    let [x, y] = parties.as_mut_slice() else {
        unreachable!()
    };
    let first = group.start(&[0, 1], MSG)?;
    let second = group.start(&[0, 1], MSG)?;
    let (p, h0) = x.commit(&first)?;
    let (q, h1) = y.commit(&first)?;
    let (p, r0) = p.reveal(&[h0, h1])?;
    let (q, r1) = q.reveal(&[h0, h1])?;
    let reveals = [r0, r1];
    let responses = vec![p.respond(&reveals)?, q.respond(&reveals)?];
    let mut wire = responses[0].encode();
    first.decode_response(0, &wire)?;
    assert!(first.decode_response(2, &wire).is_err());
    assert!(second.decode_response(0, &wire).is_err());
    assert!(first.decode_response(0, &wire[1..]).is_err());
    wire[32..36].fill(255);
    assert!(first.decode_response(0, &wire).is_err());
    assert!(matches!(
        second.finish(&reveals, responses),
        Err(Error::InvalidParameters)
    ));
    Ok(())
}

#[test]
fn fips_context_length_limit() -> Result<(), Error> {
    let (group, _) = Group::simulate(2, 2)?;
    group.start_with_context(&[0, 1], MSG, [1; 32], &[1; 255])?;
    assert!(
        group
            .start_with_context(&[0, 1], MSG, [2; 32], &[1; 256])
            .is_err()
    );
    Ok(())
}
