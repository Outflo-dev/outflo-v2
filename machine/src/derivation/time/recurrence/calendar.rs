// OUTFLŌ — THE MACHINE
// Owner: Calendar-indexed recurrence.
//
// Invalid dates are explicitly rejected,
// constrained, or skipped.
//
// Skipping does not renumber the recurrence.

use super::super::resolution::calendar::{
    CalendarDate,
    CalendarError,
    calendar_date_to_mjd,

    arithmetic::{
        CalendarUnit,
        CalendarOverflow,
        add_calendar_units,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidDatePolicy {
    Reject,
    Constrain,
    Skip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarRecurrenceError {
    ZeroStep,
    OutsideIndexRange,
    Calendar(CalendarError),
}

impl From<CalendarError> for CalendarRecurrenceError {
    fn from(error: CalendarError) -> Self {
        Self::Calendar(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarRecurrence {
    anchor: CalendarDate,
    unit: CalendarUnit,
    step: u32,
    policy: InvalidDatePolicy,
}

impl CalendarRecurrence {
    pub fn new(
        anchor: CalendarDate,
        unit: CalendarUnit,
        step: u32,
        policy: InvalidDatePolicy,
    ) -> Result<Self, CalendarRecurrenceError> {
        calendar_date_to_mjd(anchor)?;

        if step == 0 {
            return Err(CalendarRecurrenceError::ZeroStep);
        }

        Ok(Self {
            anchor,
            unit,
            step,
            policy,
        })
    }

    pub const fn anchor(self) -> CalendarDate {
        self.anchor
    }

    pub const fn unit(self) -> CalendarUnit {
        self.unit
    }

    pub const fn step(self) -> u32 {
        self.step
    }

    pub const fn policy(self) -> InvalidDatePolicy {
        self.policy
    }

    /// Resolve an indexed calendar occurrence.
    ///
    /// Positive indexes move forward.
    /// Negative indexes move backward.
    /// None denotes an explicitly skipped invalid date.
    pub fn occurrence(
        self,
        index: i64,
    ) -> Result<Option<CalendarDate>, CalendarRecurrenceError> {
        if index == 0 {
            return Ok(Some(self.anchor));
        }

        let amount = i128::from(index) * i128::from(self.step);

        let amount = i32::try_from(amount)
            .map_err(|_| {
                CalendarRecurrenceError::OutsideIndexRange
            })?;

        let overflow = match self.policy {
            InvalidDatePolicy::Constrain =>
                CalendarOverflow::Constrain,

            InvalidDatePolicy::Reject
            | InvalidDatePolicy::Skip =>
                CalendarOverflow::Reject,
        };

        match add_calendar_units(
            self.anchor,
            self.unit,
            amount,
            overflow,
        ) {
            Ok(date) => Ok(Some(date)),

            Err(CalendarError::InvalidDate)
                if self.policy == InvalidDatePolicy::Skip =>
            {
                Ok(None)
            }

            Err(error) => Err(error.into()),
        }
    }
}
