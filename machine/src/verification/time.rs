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
