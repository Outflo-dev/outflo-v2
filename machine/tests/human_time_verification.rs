use outflo::derivation::time::Instant;

use outflo::derivation::time::resolution::{
    ResolutionError,
    unix::{
        resolve_unix_milliseconds,
        resolve_abstract_time_to_unix_milliseconds,
    },
    utc::{
        UtcClockTime,
        resolve_utc_clock,
    },
    utc_tai::{
        COVERAGE_END_MS,
        UTC_REFERENCE_VERSION,
        tai_minus_utc_seconds,
    },
};

use outflo::verification::{
    Verdict,
    time::{
        verify_unix_coordinate,
        verify_utc_clock_coordinate,
    },
};

#[test]
fn verifies_extended_utc_reference() {
    assert_eq!(
        UTC_REFERENCE_VERSION,
        "IERS-C72 / IANA-2026f"
    );

    assert_eq!(
        COVERAGE_END_MS,
        1_814_140_800_000
    );

    // Independently calculated using integer arithmetic.
    // January 1, 2027, 00:00 UTC.
    let instant = Instant::from_coordinate(
        850_697_492_968_312_752_575_582_386_348
    );

    assert_eq!(
        verify_unix_coordinate(
            1_798_761_600_000,
            instant,
        ),
        Verdict::Match
    );

    // Last supported Unix millisecond.
    let last = Instant::from_coordinate(
        856_705_910_997_257_449_296_672_416_499
    );

    assert_eq!(
        verify_unix_coordinate(
            COVERAGE_END_MS - 1,
            last,
        ),
        Verdict::Match
    );

    assert_eq!(
        resolve_abstract_time_to_unix_milliseconds(last),
        Ok(Some(COVERAGE_END_MS - 1))
    );

    assert_eq!(
        tai_minus_utc_seconds(COVERAGE_END_MS - 1),
        Ok(37)
    );

    assert_eq!(
        resolve_unix_milliseconds(COVERAGE_END_MS),
        Err(ResolutionError::BeyondConfirmedCoverage)
    );

    assert_eq!(
        verify_unix_coordinate(COVERAGE_END_MS, last),
        Verdict::InsufficientEvidence
    );
}

#[test]
fn distinguishes_utc_verification_verdicts() {
    let clock = UtcClockTime {
        mjd: 57_753,
        clock_nanosecond_of_day: 86_400_123_456_789,
    };

    let instant = resolve_utc_clock(clock).unwrap();

    assert_eq!(
        verify_utc_clock_coordinate(clock, instant),
        Verdict::Match
    );

    assert_eq!(
        verify_utc_clock_coordinate(clock, Instant::ZERO),
        Verdict::Mismatch
    );

    assert_eq!(
        verify_utc_clock_coordinate(
            UtcClockTime {
                mjd: 57_754,
                ..clock
            },
            instant,
        ),
        Verdict::InvalidInput
    );

    assert_eq!(
        verify_utc_clock_coordinate(
            UtcClockTime {
                mjd: 30_000,
                clock_nanosecond_of_day: 0,
            },
            instant,
        ),
        Verdict::InsufficientEvidence
    );
}

#[cfg(feature = "human-localization")]
mod international {
    use super::*;

    use outflo::derivation::time::resolution::{
        calendar::CalendarKind,
        localization::{
            localize_instant,
            RepresentationLength,
        },
    };

    use outflo::verification::time::{
        verify_localized_time,
    };

    use outflo::diagnostics::time::{
        observe_localization,
        observe_localized_verification,
    };

    #[test]
    fn recomputes_complete_representation() {
        let instant =
            resolve_unix_milliseconds(
                1_796_185_949_704
            ).unwrap();

        let original = localize_instant(
            instant,
            CalendarKind::Japanese,
            "Asia/Tokyo",
            "ja-JP-u-ca-japanese",
            RepresentationLength::Medium,
        ).unwrap();

        assert_eq!(
            verify_localized_time(instant, &original),
            Verdict::Match
        );

        let mut altered = original.clone();
        altered.civil.offset_seconds += 1;

        assert_eq!(
            verify_localized_time(instant, &altered),
            Verdict::Mismatch
        );

        let mut altered = original.clone();
        altered.text.push('!');

        assert_eq!(
            verify_localized_time(instant, &altered),
            Verdict::Mismatch
        );

        let mut altered = original.clone();
        altered.first_weekday_iso = 1;

        assert_eq!(
            verify_localized_time(instant, &altered),
            Verdict::Mismatch
        );

        let mut altered = original.clone();
        altered.instant = Instant::ZERO;

        assert_eq!(
            verify_localized_time(instant, &altered),
            Verdict::Mismatch
        );

        let mut altered = original.clone();
        altered.locale = "!".to_owned();

        assert_eq!(
            verify_localized_time(instant, &altered),
            Verdict::InvalidInput
        );

        assert_eq!(
            verify_localized_time(Instant::MIN, &original),
            Verdict::InsufficientEvidence
        );
    }

    #[test]
    fn diagnostics_preserves_representation_and_verdict() {
        let instant =
            resolve_unix_milliseconds(
                1_796_185_949_704
            ).unwrap();

        let expected = localize_instant(
            instant,
            CalendarKind::Persian,
            "Asia/Tehran",
            "fa-IR-u-ca-persian-nu-arabext",
            RepresentationLength::Medium,
        ).unwrap();

        let (observed, derivation_report) =
            observe_localization(
                instant,
                CalendarKind::Persian,
                "Asia/Tehran",
                "fa-IR-u-ca-persian-nu-arabext",
                RepresentationLength::Medium,
            );

        assert_eq!(observed, Ok(expected.clone()));

        let (verdict, verification_report) =
            observe_localized_verification(
                instant,
                &expected,
            );

        assert_eq!(verdict, Verdict::Match);

        assert!(
            derivation_report.total_elapsed
                >= derivation_report.elapsed
        );

        assert!(
            verification_report.total_elapsed
                >= verification_report.elapsed
        );

        println!(
            "Derivation: {:?}",
            derivation_report
        );

        println!(
            "Verification: {:?}",
            verification_report
        );
    }
}
