use outflo::acceptance::accept_bytes;
use outflo::admission::admit_authorized;
use outflo::derivation::time::Instant;
use outflo::persistence::referenced::ReferenceLog;

use outflo::verification::{
    Verdict,
    verify_information,
    verify_provenance,
    verify_coordinate,
    verify_distance,
};

use std::fs;

#[test]
fn verifies_persisted_emission_against_reference() {
    let directory = std::env::temp_dir().join(
        format!("outflo-verification-{}", std::process::id())
    );

    fs::create_dir(&directory).unwrap();

    let path = directory.join("emissions.bin");

    let information = [0x00, 0xFF, 0x80, 0x55];
    let provenance = b"earth";

    let mut store = ReferenceLog::create(&path).unwrap();

    let identity = admit_authorized(
        accept_bytes(&information),
        provenance,
        &[],
        &mut store,
    ).unwrap().0;

    drop(store);

    let before = fs::read(&path).unwrap();

    let mut store = ReferenceLog::open(&path, 1024).unwrap();

    let (recovered_provenance, recovered_information) =
        store.read_indexed(identity, 1024)
            .unwrap()
            .unwrap();

    assert_eq!(
        verify_information(
            Some(&information),
            Some(&recovered_information),
        ),
        Verdict::Match
    );

    assert_eq!(
        verify_provenance(
            Some(provenance),
            Some(&recovered_provenance),
        ),
        Verdict::Match
    );

    assert_eq!(
        verify_information(
            Some(&[0x00, 0xFF, 0x80, 0x54]),
            Some(&recovered_information),
        ),
        Verdict::Mismatch
    );

    assert_eq!(
        verify_provenance(
            Some(b"inference"),
            Some(&recovered_provenance),
        ),
        Verdict::Mismatch
    );

    drop(store);

    // Verification must not alter persistence.
    assert_eq!(fs::read(&path).unwrap(), before);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn distinguishes_missing_evidence_from_mismatch() {
    assert_eq!(
        verify_information(Some(&[1, 2, 3]), None),
        Verdict::InsufficientEvidence
    );

    assert_eq!(
        verify_provenance(None, Some(b"earth")),
        Verdict::InsufficientEvidence
    );

    assert_eq!(
        verify_information(Some(&[]), Some(&[])),
        Verdict::Match
    );

    assert_eq!(
        verify_information(Some(&[0]), Some(&[1])),
        Verdict::Mismatch
    );
}

#[test]
fn verifies_coordinate_claims() {
    let correct = Instant::from_coordinate(
        390_684_692_918_707_176_836
    );

    let incorrect = Instant::from_coordinate(
        390_684_692_918_707_176_837
    );

    assert_eq!(
        verify_coordinate(1_000_000_000, correct),
        Verdict::Match
    );

    assert_eq!(
        verify_coordinate(1_000_000_000, incorrect),
        Verdict::Mismatch
    );

    assert_eq!(
        verify_coordinate(i128::MAX, Instant::ZERO),
        Verdict::InvalidInput
    );
}

#[test]
fn verifies_temporal_distance_claims() {
    assert_eq!(
        verify_distance(
            Instant::MIN,
            Instant::MAX,
            u128::MAX,
        ),
        Verdict::Match
    );

    assert_eq!(
        verify_distance(
            Instant::MIN,
            Instant::MAX,
            u128::MAX - 1,
        ),
        Verdict::Mismatch
    );

    assert_eq!(
        verify_distance(
            Instant::ZERO,
            Instant::ZERO,
            0,
        ),
        Verdict::Match
    );
}
