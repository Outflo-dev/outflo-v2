use outflo::derivation::time::Instant;

use outflo::derivation::time::resolution::unix::{
    resolve_unix_milliseconds,
    resolve_abstract_time_to_unix_milliseconds,
};

use outflo::verification::Verdict;

use outflo::verification::time::{
    verify_unix_coordinate,
    verify_unix_recovery,
};

use outflo::diagnostics::time::{
    observe_unix_resolution,
    observe_unix_recovery,
};

use outflo::diagnostics::process_resources;

use std::hint::black_box;
use std::time::Instant as MonotonicInstant;

const UNIX_MS: i64 = 1_796_083_200_000;

// December 1, 2026, 00:00:00 UTC.
// Independently calculated integer reference.
const COORDINATE: i128 =
    849_651_083_086_799_287_273_142_662_432;

#[test]
fn verifies_forward_resolution_claims() {
    let reference = Instant::from_coordinate(COORDINATE);

    assert_eq!(
        verify_unix_coordinate(UNIX_MS, reference),
        Verdict::Match
    );

    assert_eq!(
        verify_unix_coordinate(
            UNIX_MS,
            reference.advance(1).unwrap(),
        ),
        Verdict::Mismatch
    );

    assert_eq!(
        verify_unix_coordinate(0, reference),
        Verdict::InsufficientEvidence
    );
}

#[test]
fn verifies_reverse_resolution_claims() {
    let reference = Instant::from_coordinate(COORDINATE);

    assert_eq!(
        verify_unix_recovery(reference, Some(UNIX_MS)),
        Verdict::Match
    );

    assert_eq!(
        verify_unix_recovery(
            reference,
            Some(UNIX_MS + 1),
        ),
        Verdict::Mismatch
    );

    let between = reference.advance(1).unwrap();

    assert_eq!(
        verify_unix_recovery(between, None),
        Verdict::Match
    );

    assert_eq!(
        verify_unix_recovery(between, Some(UNIX_MS)),
        Verdict::Mismatch
    );
}

#[test]
fn diagnostics_preserves_resolution_results() {
    let ordinary =
        resolve_unix_milliseconds(UNIX_MS);

    let (observed, forward_report) =
        observe_unix_resolution(UNIX_MS);

    assert_eq!(ordinary, observed);

    let instant = observed.unwrap();

    assert_eq!(instant.coordinate(), COORDINATE);

    let ordinary_reverse =
        resolve_abstract_time_to_unix_milliseconds(
            instant
        );

    let (observed_reverse, reverse_report) =
        observe_unix_recovery(instant);

    assert_eq!(ordinary_reverse, observed_reverse);
    assert_eq!(observed_reverse, Ok(Some(UNIX_MS)));

    // Diagnostic observation must preserve failures too.
    assert_eq!(
        observe_unix_resolution(0).0,
        resolve_unix_milliseconds(0)
    );

    println!("\n=== TEMPORAL RESOLUTION ===");
    println!("Original Unix: {}", UNIX_MS);
    println!("Abstract Time: {}", instant.coordinate());
    println!("Recovered Unix: {}", UNIX_MS);

    println!("\n=== FORWARD DIAGNOSTICS ===");
    println!("{:#?}", forward_report);
    println!("CPU: {:?}", forward_report.cpu_elapsed());

    println!("\n=== REVERSE DIAGNOSTICS ===");
    println!("{:#?}", reverse_report);
    println!("CPU: {:?}", reverse_report.cpu_elapsed());

    println!("\nDiagnostic equivalence: PASS");
}

#[test]
fn measures_resolution_batch() {
    const COUNT: i64 = 10_000;

    let before = process_resources();
    let start = MonotonicInstant::now();

    for index in 0..COUNT {
        black_box(
            resolve_unix_milliseconds(
                black_box(UNIX_MS + index)
            ).unwrap()
        );
    }

    let forward_elapsed = start.elapsed();
    let after = process_resources();

    let forward_cpu = after.cpu_time.and_then(|end| {
        before.cpu_time.and_then(|begin| {
            end.checked_sub(begin)
        })
    });

    println!("\n=== FORWARD BATCH ===");
    println!("Operations: {}", COUNT);
    println!("Elapsed: {:?}", forward_elapsed);
    println!("CPU: {:?}", forward_cpu);
    println!("Resources: {:?}", after);

    // Prepare reverse inputs outside the measured interval.
    let coordinates: Vec<Instant> = (0..COUNT)
        .map(|index| {
            resolve_unix_milliseconds(
                UNIX_MS + index
            ).unwrap()
        })
        .collect();

    let before = process_resources();
    let start = MonotonicInstant::now();

    for (index, &instant) in coordinates.iter().enumerate() {
        let recovered =
            resolve_abstract_time_to_unix_milliseconds(
                black_box(instant)
            ).unwrap();

        assert_eq!(
            recovered,
            Some(UNIX_MS + index as i64)
        );
    }

    let reverse_elapsed = start.elapsed();
    let after = process_resources();

    let reverse_cpu = after.cpu_time.and_then(|end| {
        before.cpu_time.and_then(|begin| {
            end.checked_sub(begin)
        })
    });

    println!("\n=== REVERSE BATCH ===");
    println!("Operations: {}", COUNT);
    println!("Elapsed: {:?}", reverse_elapsed);
    println!("CPU: {:?}", reverse_cpu);
    println!("Resources: {:?}", after);

    println!("\nExact batch recovery: PASS");
}
