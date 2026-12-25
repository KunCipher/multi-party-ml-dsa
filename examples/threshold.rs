use multi_party_ml_dsa::threshold::{Error, Group, verify};

fn main() -> Result<(), Error> {
    let message = b"KunCipher research demo";
    let (pair, parties) = Group::simulate(2, 2)?;
    let mut iter = parties.into_iter();
    let mut device = iter.next().unwrap();
    let mut service = iter.next().unwrap();
    let signature = pair.sign_local(&mut [&mut device, &mut service], message)?;
    verify(pair.public_key(), message, &signature)?;
    println!(
        "2/2 verified one ML-DSA-44 signature ({} bytes)",
        signature.len()
    );

    let (group, parties) = Group::simulate(3, 5)?;
    // Participants 1 and 3 are offline and their shares are dropped.
    let mut selected: Vec<_> = parties
        .into_iter()
        .filter(|p| [0, 2, 4].contains(&p.id()))
        .collect();
    let mut refs = selected.iter_mut().collect::<Vec<_>>();
    let signature = group.sign_local(&mut refs, message)?;
    verify(group.public_key(), message, &signature)?;
    println!(
        "3/5 verified one ML-DSA-44 signature ({} bytes)",
        signature.len()
    );
    Ok(())
}
