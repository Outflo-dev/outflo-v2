// OUTFLŌ — THE MACHINE
// Owner: Automatic civil recurrence discovery.
//
// Calendar difference owns calendar quantities.
// Civil resolution owns candidate-day boundaries.
// Recurrence owns indexed resolution.
// CoordinateSet owns exact canonical membership.

use super::{
    CalendarRecurrence,
    CivilRecurrence,
    RecurrenceSlice,
    CompoundOperation,
    CompoundResult,
    CompoundError,
    compose_recurrences,
};

use super::super::{
    interval::CoordinateSet,
    resolution::{
        calendar::{
            CalendarDate,
            CalendarError,
            CalendarDifferenceError,
            calendar_date_from_mjd,
            calendar_difference,
            arithmetic::CalendarOverflow,
        },
        civil::{
            CivilError,
            civil_candidate_day_bounds,
        },
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilIndexRange {
    pub first: i64,
    pub last: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CivilDiscoveryError {
    Civil(CivilError),
    Calendar(CalendarError),
    Difference(CalendarDifferenceError),
    Compound(CompoundError),
    InvalidDifference,
}

impl From<CivilError> for CivilDiscoveryError {
    fn from(error: CivilError) -> Self {
        Self::Civil(error)
    }
}

impl From<CalendarError> for CivilDiscoveryError {
    fn from(error: CalendarError) -> Self {
        Self::Calendar(error)
    }
}

impl From<CalendarDifferenceError>
    for CivilDiscoveryError
{
    fn from(error: CalendarDifferenceError) -> Self {
        Self::Difference(error)
    }
}

impl From<CompoundError> for CivilDiscoveryError {
    fn from(error: CompoundError) -> Self {
        Self::Compound(error)
    }
}

/// Recover adjacent calendar-unit boundaries.
/// Constrain is used for discovery only.
/// Actual occurrence resolution retains its own policy.
fn unit_bounds(
    rule: CalendarRecurrence,
    destination: CalendarDate,
) -> Result<(i64, i64), CivilDiscoveryError> {
    let unit = rule.unit();

    let difference = calendar_difference(
        rule.anchor(),
        destination,
        &[unit],
        CalendarOverflow::Constrain,
    )?;

    let [component] = difference.components() else {
        return Err(
            CivilDiscoveryError::InvalidDifference
        );
    };

    if component.unit != unit {
        return Err(
            CivilDiscoveryError::InvalidDifference
        );
    }

    let amount = i64::from(component.amount);
    let residual = difference.remaining_days();

    Ok((
        amount - i64::from(residual < 0),
        amount + i64::from(residual > 0),
    ))
}

fn ceil_div(value: i64, divisor: i64) -> i64 {
    value.div_euclid(divisor)
        + i64::from(value.rem_euclid(divisor) != 0)
}

fn indexes_for_days(
    rule: CalendarRecurrence,
    first_mjd: i64,
    last_mjd: i64,
) -> Result<Option<CivilIndexRange>, CivilDiscoveryError> {
    let calendar = rule.anchor().calendar;

    let first_date =
        calendar_date_from_mjd(first_mjd, calendar)?;

    let last_date =
        calendar_date_from_mjd(last_mjd, calendar)?;

    let (_, lower) = unit_bounds(rule, first_date)?;
    let (upper, _) = unit_bounds(rule, last_date)?;

    let step = i64::from(rule.step());

    let first = ceil_div(lower, step);
    let last = upper.div_euclid(step);

    if first > last {
        return Ok(None);
    }

    Ok(Some(CivilIndexRange { first, last }))
}

/// Discover conservative, normalized candidate ranges.
/// Original indexes are never evaluated twice.
pub fn civil_candidate_indexes_in_window(
    rule: &CivilRecurrence,
    window: &CoordinateSet,
) -> Result<Vec<CivilIndexRange>, CivilDiscoveryError> {
    let mut ranges = Vec::new();

    for span in window.spans() {
        let (first, last) =
            civil_candidate_day_bounds(
                span.first(),
                span.last(),
            )?;

        if let Some(range) = indexes_for_days(
            rule.calendar(),
            first,
            last,
        )? {
            ranges.push(range);
        }
    }

    ranges.sort_unstable_by_key(|range| range.first);

    let mut normalized: Vec<CivilIndexRange> =
        Vec::new();

    for range in ranges {
        if let Some(previous) = normalized.last_mut() {
            if range.first <= previous.last
                || previous.last.checked_add(1)
                    == Some(range.first)
            {
                previous.last =
                    previous.last.max(range.last);
                continue;
            }
        }

        normalized.push(range);
    }

    Ok(normalized)
}

/// Discover and resolve civil recurrence membership.
///
/// Budgets count original candidate indexes.
/// All skipped and filtered evidence remains available.
/// Resolution errors are never silently suppressed.
///
/// Rejection within the conservative candidate
/// envelope fails the operation.
pub fn discover_civil_in_window(
    rule: &CivilRecurrence,
    window: &CoordinateSet,
    max_evaluations: usize,
) -> Result<CompoundResult, CivilDiscoveryError> {
    let ranges =
        civil_candidate_indexes_in_window(
            rule,
            window,
        )?;

    if ranges.is_empty() {
        return Ok(CompoundResult {
            evidence: Vec::new(),
            selected: Vec::new(),
        });
    }

    let slices: Vec<_> = ranges
        .into_iter()
        .map(|range| RecurrenceSlice::Civil {
            rule: rule.clone(),
            start: range.first,
            end: range.last,
        })
        .collect();

    let mut result = compose_recurrences(
        &slices,
        CompoundOperation::Union,
        max_evaluations,
    ).map_err(|error| {
        match error {
            CompoundError::Civil {
                index,
                error,
                ..
            } => CompoundError::Civil {
                branch: 0,
                index,
                error,
            },
            other => other,
        }
    })?;

    // All slices belong to one original recurrence.
    for evidence in &mut result.evidence {
        evidence.branch = 0;
    }

    result.selected.retain(|occurrence| {
        window.contains(occurrence.instant)
    });

    Ok(result)
}
