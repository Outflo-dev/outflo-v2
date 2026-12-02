// OUTFLŌ — THE MACHINE
// Owner: Temporal Verification
//
// Evaluate temporal claims using canonical Derivation.

use super::{Verdict, compare};

use crate::derivation::time::Instant;
use crate::derivation::time::resolution::ResolutionError;
use crate::derivation::time::resolution::unix::{
    resolve_unix_milliseconds,
    resolve_abstract_time_to_unix_milliseconds,
};

fn evaluate_error(error: ResolutionError) -> Verdict {
    match error {
        ResolutionError::BeforeSupportedHistory |
        ResolutionError::BeyondConfirmedCoverage => {
            Verdict::InsufficientEvidence
        }

        ResolutionError::OutsideAbstractTime => {
            Verdict::InvalidInput
        }
    }
}

/// Verify a claimed Abstract Time coordinate.
pub fn verify_unix_coordinate(
    unix_ms: i64,
    claimed: Instant,
) -> Verdict {
    match resolve_unix_milliseconds(unix_ms) {
        Ok(resolved) => compare(
            Some(&resolved),
            Some(&claimed),
        ),

        Err(error) => evaluate_error(error),
    }
}

/// Verify an exact reverse-resolution claim.
///
/// None claims that no exact Unix representation
/// exists within the supported coverage.
pub fn verify_unix_recovery(
    instant: Instant,
    claimed: Option<i64>,
) -> Verdict {
    match resolve_abstract_time_to_unix_milliseconds(
        instant
    ) {
        Ok(resolved) => compare(
            Some(&resolved),
            Some(&claimed),
        ),

        Err(error) => evaluate_error(error),
    }
}

/// Verify an exact UTC clock-to-coordinate claim.
pub fn verify_utc_clock_coordinate(
    clock: crate::derivation::time::resolution::utc::UtcClockTime,
    claimed: Instant,
) -> Verdict {
    use crate::derivation::time::resolution::utc::{
        resolve_utc_clock,
        UtcError,
    };

    match resolve_utc_clock(clock) {
        Ok(resolved) => compare(
            Some(&resolved),
            Some(&claimed),
        ),

        Err(UtcError::Resolution(error)) =>
            evaluate_error(error),

        Err(UtcError::InvalidNanosecondOfDay) =>
            Verdict::InvalidInput,
    }
}

#[cfg(feature = "human-localization")]
fn evaluate_localization_error(
    error: crate::derivation::time::resolution::localization::LocalizationError,
) -> Verdict {
    use crate::derivation::time::resolution::{
        localization::LocalizationError as L,
        calendar::CalendarError as C,
        civil::CivilError as Z,
        utc::UtcError as U,
    };

    match error {
        L::Civil(Z::Utc(U::Resolution(error))) |
        L::Civil(Z::Calendar(C::Utc(U::Resolution(error)))) |
        L::Calendar(C::Utc(U::Resolution(error))) => {
            evaluate_error(error)
        }

        L::WeekDataUnavailable |
        L::FormatterUnavailable |
        L::Calendar(C::OutsideCalendarRange) |
        L::Civil(Z::OutsideCivilRange) |
        L::Civil(Z::Calendar(C::OutsideCalendarRange)) => {
            Verdict::InsufficientEvidence
        }

        _ => Verdict::InvalidInput,
    }
}

/// Independently recompute a complete temporal
/// representation from the supplied canonical Instant.
///
/// Verifies the claimed representation under its
/// stated calendar, timezone and locale configuration.
/// Does not authenticate an external clock or emitter.
#[cfg(feature = "human-localization")]
pub fn verify_localized_time(
    instant: Instant,
    claimed: &crate::derivation::time::resolution::localization::LocalizedTime,
) -> Verdict {
    use crate::derivation::time::resolution::localization::{
        localize_instant,
    };

    match localize_instant(
        instant,
        claimed.civil.clock.date.calendar,
        &claimed.civil.timezone,
        &claimed.locale,
        claimed.length,
    ) {
        Ok(resolved) => compare(
            Some(&resolved),
            Some(claimed),
        ),

        Err(error) => evaluate_localization_error(error),
    }
}
