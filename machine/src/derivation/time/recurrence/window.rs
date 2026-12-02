// OUTFLŌ — THE MACHINE
// Owner: Window-based recurrence enumeration.
//
// Recurrence owns occurrence resolution.
// CoordinateSet owns canonical membership.
// Compound recurrence owns occurrence evidence.
//
// Fixed recurrence discovers exact index ranges.
// Civil recurrence consumes explicit candidate ranges.
// No occurrence identity is renumbered.

use super::{
    FixedRecurrence,
    RecurrenceSlice,
    CompoundOperation,
    CompoundResult,
    CompoundError,
    compose_recurrences,
};

use super::super::interval::{
    CoordinateSpan,
    CoordinateSet,
};

#[cfg(feature = "human-civil")]
use super::CivilRecurrence;

/// Inclusive indexes participating in a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedIndexRange {
    pub first: u128,
    pub last: u128,
}

fn indexes_for_span(
    rule: FixedRecurrence,
    span: CoordinateSpan,
) -> Option<FixedIndexRange> {
    let anchor = rule.anchor();
    let step = rule.step().outfloseconds();

    let (near, far) = if rule.is_backward() {
        if span.first() > anchor {
            return None;
        }

        (
            span.last().min(anchor),
            span.first(),
        )
    } else {
        if span.last() < anchor {
            return None;
        }

        (
            span.first().max(anchor),
            span.last(),
        )
    };

    let first = anchor.distance(near).div_ceil(step);
    let last = anchor.distance(far) / step;

    if first > last {
        return None;
    }

    Some(FixedIndexRange {
        first,
        last,
    })
}

/// Discover exact participating indexes without
/// resolving preceding occurrences.
///
/// Ranges are ordered by original recurrence index.
/// Coordinate membership remains owned by CoordinateSet.
pub fn fixed_indexes_in_window(
    rule: FixedRecurrence,
    window: &CoordinateSet,
) -> Vec<FixedIndexRange> {
    let mut ranges: Vec<FixedIndexRange> = window
        .spans()
        .iter()
        .copied()
        .filter_map(|span| {
            indexes_for_span(rule, span)
        })
        .collect();

    ranges.sort_unstable_by_key(|range| range.first);

    ranges
}

fn empty_result() -> CompoundResult {
    CompoundResult {
        evidence: Vec::new(),
        selected: Vec::new(),
    }
}

/// Enumerate one fixed recurrence within canonical
/// window membership.
///
/// Work depends on participating occurrence indexes,
/// not distance from the original anchor.
///
/// The entire evaluation budget is established by
/// compound recurrence before resolving occurrences.
pub fn enumerate_fixed_in_window(
    rule: FixedRecurrence,
    window: &CoordinateSet,
    max_evaluations: usize,
) -> Result<CompoundResult, CompoundError> {
    let ranges = fixed_indexes_in_window(rule, window);

    if ranges.is_empty() {
        return Ok(empty_result());
    }

    let slices: Vec<RecurrenceSlice> = ranges
        .into_iter()
        .map(|range| {
            RecurrenceSlice::Fixed {
                rule,
                start: range.first,
                end: range.last,
            }
        })
        .collect();

    let mut result = compose_recurrences(
        &slices,
        CompoundOperation::Union,
        max_evaluations,
    )?;

    // Slices are an evaluation partition of one rule.
    // They are not independently anchored recurrences.
    for evidence in &mut result.evidence {
        evidence.branch = 0;
    }

    Ok(result)
}

/// Enumerate civil occurrences within an explicit
/// candidate-index envelope.
///
/// The result is complete within the supplied envelope,
/// not a claim about indexes outside that envelope.
///
/// Skipped and out-of-window source evidence remains
/// inspectable. Only selected coordinates are filtered.
///
/// Missing scientific coverage and rejected civil
/// resolutions fail the operation rather than silently
/// disappearing from the result.
#[cfg(feature = "human-civil")]
pub fn enumerate_civil_in_window(
    rule: &CivilRecurrence,
    start: i64,
    end: i64,
    window: &CoordinateSet,
    max_evaluations: usize,
) -> Result<CompoundResult, CompoundError> {
    if start > end {
        return Err(
            CompoundError::InvalidRange { branch: 0 }
        );
    }

    if window.is_empty() {
        return Ok(empty_result());
    }

    let mut result = compose_recurrences(
        &[RecurrenceSlice::Civil {
            rule: rule.clone(),
            start,
            end,
        }],
        CompoundOperation::Union,
        max_evaluations,
    )?;

    result.selected.retain(|occurrence| {
        window.contains(occurrence.instant)
    });

    Ok(result)
}
