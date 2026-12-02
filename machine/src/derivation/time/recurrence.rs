// OUTFLŌ — THE MACHINE
// Owner: Indexed temporal recurrence.
//
// Every occurrence is derived from its original anchor.
// Previous occurrences do not redefine the recurrence.
//
// Fixed recurrence uses canonical Duration.
// Calendar recurrence uses calendar arithmetic.

use super::{
    Instant,
    quantity::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecurrenceError {
    ZeroStep,
    OutsideDomain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedRecurrence {
    anchor: Instant,
    step: Duration,
    backward: bool,
}

impl FixedRecurrence {
    pub fn new(
        anchor: Instant,
        step: Duration,
        backward: bool,
    ) -> Result<Self, RecurrenceError> {
        if step == Duration::ZERO {
            return Err(RecurrenceError::ZeroStep);
        }

        Ok(Self {
            anchor,
            step,
            backward,
        })
    }

    pub const fn anchor(self) -> Instant {
        self.anchor
    }

    pub const fn step(self) -> Duration {
        self.step
    }

    pub const fn is_backward(self) -> bool {
        self.backward
    }

    /// Resolve an occurrence directly by its index.
    ///
    /// Index zero is the original anchor.
    /// No preceding occurrences need to be generated.
    pub fn occurrence(
        self,
        index: u128,
    ) -> Result<Instant, RecurrenceError> {
        let distance = self.step.checked_mul(index)
            .ok_or(RecurrenceError::OutsideDomain)?;

        let result = if self.backward {
            distance.retreat(self.anchor)
        } else {
            distance.advance(self.anchor)
        };

        result.ok_or(RecurrenceError::OutsideDomain)
    }

    /// Recover the exact occurrence index.
    ///
    /// Coordinates between occurrences are not
    /// rounded into the recurrence.
    pub fn index_of(self, instant: Instant) -> Option<u128> {
        if instant == self.anchor {
            return Some(0);
        }

        if self.backward && instant > self.anchor {
            return None;
        }

        if !self.backward && instant < self.anchor {
            return None;
        }

        let distance = self.anchor.distance(instant);
        let step = self.step.outfloseconds();

        if distance % step != 0 {
            return None;
        }

        Some(distance / step)
    }
}

#[cfg(feature = "human-calendar")]
mod calendar;

#[cfg(feature = "human-calendar")]
pub use calendar::{
    CalendarRecurrence,
    CalendarRecurrenceError,
    InvalidDatePolicy,
};

#[cfg(feature = "human-civil")]
mod civil;

#[cfg(feature = "human-civil")]
pub use civil::{
    CivilRecurrence,
    CivilRecurrenceError,
    CivilOccurrence,
    GapPolicy,
    FoldPolicy,
};

mod compound;

pub use compound::{
    CompoundOperation,
    CompoundError,
    RecurrenceSlice,
    OccurrenceIndex,
    ResolvedOccurrence,
    OccurrenceEvidence,
    CompoundOccurrence,
    CompoundResult,
    compose_recurrences,
};

#[cfg(feature = "human-calendar")]
mod weekday;

#[cfg(feature = "human-calendar")]
pub use weekday::{
    WeekdaySelector,
    WeekdaySelectorError,
    CalendarSelection,
    select_calendar_occurrence,
};

mod exclusion;

pub use exclusion::{
    CompoundExclusionResult,
    apply_coordinate_exclusions,
};

#[cfg(feature = "human-calendar")]
pub use exclusion::CalendarDateExclusions;

mod window;

pub use window::{
    FixedIndexRange,
    fixed_indexes_in_window,
    enumerate_fixed_in_window,
};

#[cfg(feature = "human-civil")]
pub use window::enumerate_civil_in_window;

#[cfg(feature = "human-civil")]
mod discovery;

#[cfg(feature = "human-civil")]
pub use discovery::{
    CivilIndexRange,
    CivilDiscoveryError,
    civil_candidate_indexes_in_window,
    discover_civil_in_window,
};
