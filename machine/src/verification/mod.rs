// OUTFLŌ — THE MACHINE
// Owner: Verification
//
// Evaluate claims against evidence.
// No canonical writes.
// No independent mathematical ownership.

use crate::derivation::time::{
    Instant,
    resolve_si_nanoseconds,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Match,
    Mismatch,
    InsufficientEvidence,
    InvalidInput,
}

fn compare<T: PartialEq + ?Sized>(
    reference: Option<&T>,
    observed: Option<&T>,
) -> Verdict {
    match (reference, observed) {
        (Some(reference), Some(observed)) => {
            if reference == observed {
                Verdict::Match
            } else {
                Verdict::Mismatch
            }
        }
        _ => Verdict::InsufficientEvidence,
    }
}

/// Compare original and recovered binary information.
pub fn verify_information(
    reference: Option<&[u8]>,
    recovered: Option<&[u8]>,
) -> Verdict {
    compare(reference, recovered)
}

/// Compare attribution against supplied reference evidence.
///
/// This establishes agreement with the reference.
/// It does not independently authenticate the emitter.
pub fn verify_provenance(
    reference: Option<&[u8]>,
    recovered: Option<&[u8]>,
) -> Verdict {
    compare(reference, recovered)
}

/// Recompute a claimed coordinate using canonical Derivation.
pub fn verify_coordinate(
    si_nanoseconds: i128,
    claimed: Instant,
) -> Verdict {
    match resolve_si_nanoseconds(si_nanoseconds) {
        Some(resolved) => compare(
            Some(&resolved),
            Some(&claimed),
        ),
        None => Verdict::InvalidInput,
    }
}

/// Recompute a claimed temporal distance.
///
/// Distance remains owned by Derivation.
pub fn verify_distance(
    first: Instant,
    second: Instant,
    claimed: u128,
) -> Verdict {
    let resolved = first.distance(second);

    compare(Some(&resolved), Some(&claimed))
}

pub mod time;
