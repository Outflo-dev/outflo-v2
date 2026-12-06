// OUTFLŌ — HUMAN TIME
//
// Repeatable live composition using existing Machine
// owners. This example owns no canonical mathematics.
//
// The original observation is persisted before
// temporal derivation. Representations are derived
// from the recovered source information.

#[cfg(not(feature = "human-localization"))]
fn main() {
    eprintln!("Requires the human-localization feature.");
    std::process::exit(1);
}

#[cfg(feature = "human-localization")]
fn main() {
    use std::time::{
        SystemTime,
        UNIX_EPOCH,
        Instant as MonotonicInstant,
    };

    use outflo::acceptance::accept_bytes;
    use outflo::admission::admit_authorized;
    use outflo::persistence::referenced::ReferenceLog;

    use outflo::derivation::time::resolution::{
        calendar::*,
        civil::*,
        localization::*,
        tai::project_tai_nanoseconds,
        utc::project_utc_clock_nearest_nanosecond,
        utc_tai::{
            UTC_REFERENCE_VERSION,
            COVERAGE_END_MS,
        },
        unix::resolve_abstract_time_to_unix_milliseconds,
    };

    use outflo::verification::{
        Verdict,
        time::{
            verify_unix_coordinate,
            verify_utc_clock_coordinate,
        },
    };

    use outflo::diagnostics::{
        process_resources,
        time::{
            observe_unix_resolution,
            observe_localization,
            observe_localized_verification,
        },
    };

    let path = std::env::args_os()
        .nth(1)
        .expect("Supply a new persistence file path");

    // Capture one real observation at millisecond
    // precision. No artificial precision is claimed.
    let captured = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("System clock precedes Unix epoch")
            .as_millis()
    ).unwrap();

    let original_bytes = captured.to_le_bytes();

    let provenance =
        b"std::time::SystemTime; Unix milliseconds; i64 LE";

    let before = process_resources();
    let total_start = MonotonicInstant::now();

    println!("=== ORIGINAL OBSERVATION ===");
    println!("Unix milliseconds: {captured}");
    println!("Source bytes: {original_bytes:02x?}");

    // Acceptance, admission and persistence.
    let identity = {
        let mut persistence =
            ReferenceLog::create(std::path::Path::new(&path))
                .unwrap();

        admit_authorized(
            accept_bytes(&original_bytes),
            provenance,
            &[],
            &mut persistence,
        ).unwrap().0
    };

    println!("\n=== PERSISTED EMISSION ===");
    println!("Identity: {identity}");

    // Close and reopen before derivation.
    let mut persistence =
        ReferenceLog::open(std::path::Path::new(&path), 4096).unwrap();

    let (stored_provenance, stored_information) =
        persistence.read_indexed(identity, 4096)
            .unwrap()
            .expect("Persisted emission missing");

    assert_eq!(
        stored_provenance.as_slice(),
        provenance
    );

    assert_eq!(
        stored_information.as_slice(),
        original_bytes.as_slice()
    );

    println!("Provenance recovery: PASS");
    println!("Information recovery: PASS");

    // All subsequent derivations originate from
    // the recovered emission.
    let recovered_unix = i64::from_le_bytes(
        stored_information.as_slice()
            .try_into()
            .unwrap()
    );

    let (resolved, resolution_report) =
        observe_unix_resolution(recovered_unix);

    let instant = resolved.unwrap();

    println!("\n=== CANONICAL TEMPORAL RESOLUTION ===");
    println!("Abstract: {}", instant.coordinate());

    assert_eq!(
        verify_unix_coordinate(recovered_unix, instant),
        Verdict::Match
    );

    assert_eq!(
        resolve_abstract_time_to_unix_milliseconds(instant),
        Ok(Some(recovered_unix))
    );

    let tai = project_tai_nanoseconds(instant);

    println!(
        "TAI nanoseconds: {}",
        tai.nearest_nanoseconds()
    );

    let utc =
        project_utc_clock_nearest_nanosecond(instant)
            .unwrap();

    println!("UTC clock: {utc:?}");

    assert_eq!(
        verify_utc_clock_coordinate(utc, instant),
        Verdict::Match
    );

    println!("Unix verification: MATCH");
    println!("UTC verification: MATCH");
    println!("Unix recovery: PASS");

    // Exercise every supported calendar and every
    // bundled timezone against persisted reality.
    println!("\n=== INTERNATIONAL COMPOSITION ===");

    let start = MonotonicInstant::now();
    let mut combinations = 0;

    for timezone in supported_timezones() {
        for &calendar in SUPPORTED_CALENDARS {
            let civil =
                project_civil_nearest_nanosecond(
                    instant,
                    calendar,
                    timezone,
                ).unwrap();

            let recovery = resolve_civil_clock(
                civil.clock,
                timezone,
            ).unwrap();

            match recovery {
                CivilResolution::Unique(value) => {
                    assert_eq!(value, instant);
                }

                CivilResolution::Ambiguous {
                    earlier,
                    later,
                } => {
                    assert!(
                        earlier == instant ||
                        later == instant
                    );
                }

                CivilResolution::Nonexistent => {
                    panic!("Civil recovery failed");
                }
            }

            combinations += 1;
        }
    }

    assert_eq!(combinations, 10_764);

    println!("Calendar/timezone recoveries: {combinations}");
    println!("Composition elapsed: {:?}", start.elapsed());

    // Exercise localized representations and
    // explicit numeric fallbacks.
    let cases = [
        ("en-US-u-ca-gregory-hc-h12",
            "America/New_York", CalendarKind::Gregorian),

        ("en-GB-u-ca-gregory-hc-h23",
            "Europe/London", CalendarKind::Gregorian),

        ("ja-JP-u-ca-japanese",
            "Asia/Tokyo", CalendarKind::Japanese),

        ("zh-CN-u-ca-chinese",
            "Asia/Shanghai", CalendarKind::Chinese),

        ("th-TH-u-ca-buddhist-nu-thai",
            "Asia/Bangkok", CalendarKind::Buddhist),

        ("he-IL-u-ca-hebrew",
            "Asia/Jerusalem", CalendarKind::Hebrew),

        ("fa-IR-u-ca-persian-nu-arabext",
            "Asia/Tehran", CalendarKind::Persian),

        ("hi-IN-u-ca-indian-nu-deva",
            "Asia/Kolkata", CalendarKind::Indian),

        ("ar-SA-u-ca-islamic-umalqura-nu-arab",
            "Asia/Riyadh", CalendarKind::HijriUmmAlQura),

        ("am-ET-u-ca-ethiopic",
            "Africa/Addis_Ababa", CalendarKind::Ethiopian),

        ("en-US",
            "UTC", CalendarKind::Iso),

        ("en-US",
            "UTC", CalendarKind::Julian),

        ("en-US",
            "UTC", CalendarKind::HijriSimulatedMecca),
    ];

    println!("\n=== VERIFIED REPRESENTATIONS ===");

    let mut verified = 0;

    for (locale, timezone, calendar) in cases {
        let (result, derivation_report) =
            observe_localization(
                instant,
                calendar,
                timezone,
                locale,
                RepresentationLength::Medium,
            );

        let representation = result.unwrap();

        let (verdict, verification_report) =
            observe_localized_verification(
                instant,
                &representation,
            );

        assert_eq!(verdict, Verdict::Match);

        println!("\n{locale} | {timezone}");
        println!("{}", representation.text);
        println!("Kind: {:?}", representation.representation_kind);
        println!("First weekday: {}", representation.first_weekday_iso);
        println!("Verification: {verdict:?}");
        println!("Derivation: {:?}", derivation_report.elapsed);
        println!("Verification: {:?}", verification_report.elapsed);

        verified += 1;
    }

    assert_eq!(verified, 13);

    // Derivation and verification must not modify
    // the admitted source information.
    let (final_provenance, final_information) =
        persistence.read_indexed(identity, 4096)
            .unwrap()
            .unwrap();

    assert_eq!(final_provenance, stored_provenance);
    assert_eq!(final_information, stored_information);

    let elapsed = total_start.elapsed();
    let after = process_resources();

    println!("\n=== REFERENCE INFORMATION ===");
    println!("UTC reference: {UTC_REFERENCE_VERSION}");
    println!("UTC coverage end: {COVERAGE_END_MS}");
    println!("Timezone database: {:?}", timezone_database_version());
    println!("Localization: {LOCALIZATION_IMPLEMENTATION}");

    println!("\n=== FINAL DIAGNOSTICS ===");
    println!("Resolution: {resolution_report:?}");
    println!("Total elapsed: {elapsed:?}");
    println!("Resources before: {before:?}");
    println!("Resources after: {after:?}");

    println!("\n=== FINAL PROOF SUMMARY ===");
    println!("Emission identity: {identity}");
    println!("Abstract coordinate: {}", instant.coordinate());
    println!("International recoveries: {combinations}");
    println!("Verified representations: {verified}");
    println!("Persisted information unchanged: PASS");

    println!("\nHUMAN TIME LIVE COMPOSITION: PASS");
}
