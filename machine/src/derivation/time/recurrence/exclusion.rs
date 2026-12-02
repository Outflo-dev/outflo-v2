// OUTFLŌ — THE MACHINE
// Owner: Explicit recurrence exclusions.
//
// Calendar exclusions operate on intended dates.
// Coordinate exclusions operate on resolved Time.
//
// Exclusion does not erase occurrence evidence,
// redefine anchors, or renumber indexes.

use super::{
    CompoundOccurrence,
    CompoundResult,
    OccurrenceEvidence,
};

use super::super::interval::CoordinateSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompoundExclusionResult {
    pub evidence: Vec<OccurrenceEvidence>,
    pub selected: Vec<CompoundOccurrence>,
    pub excluded: Vec<CompoundOccurrence>,
}

/// Partition the selected compound coordinates using
/// existing canonical membership.
///
/// Original source evidence remains unchanged.
/// Both selected and excluded coordinates retain
/// their original evidence links.
pub fn apply_coordinate_exclusions(
    result: CompoundResult,
    exclusions: &CoordinateSet,
) -> CompoundExclusionResult {
    let CompoundResult {
        evidence,
        selected,
    } = result;

    let (excluded, selected) = selected
        .into_iter()
        .partition(|occurrence| {
            exclusions.contains(occurrence.instant)
        });

    CompoundExclusionResult {
        evidence,
        selected,
        excluded,
    }
}

#[cfg(feature = "human-calendar")]
use std::collections::BTreeSet;

#[cfg(feature = "human-calendar")]
use super::super::resolution::calendar::{
    CalendarDate,
    CalendarError,
    calendar_date_to_mjd,
};

/// Explicit intended calendar-day exclusions.
///
/// Different calendar representations of the same
/// day identify one exclusion.
///
/// Calendar-day identity is not an atomic coordinate.
#[cfg(feature = "human-calendar")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CalendarDateExclusions {
    days: BTreeSet<i64>,
}

#[cfg(feature = "human-calendar")]
impl CalendarDateExclusions {
    pub fn new(
        dates: &[CalendarDate],
    ) -> Result<Self, CalendarError> {
        let mut days = BTreeSet::new();

        for &date in dates {
            days.insert(calendar_date_to_mjd(date)?);
        }

        Ok(Self { days })
    }

    pub fn contains(
        &self,
        date: CalendarDate,
    ) -> Result<bool, CalendarError> {
        Ok(
            self.days.contains(
                &calendar_date_to_mjd(date)?
            )
        )
    }

    pub fn len(&self) -> usize {
        self.days.len()
    }

    pub fn is_empty(&self) -> bool {
        self.days.is_empty()
    }
}
