// OUTFLŌ — THE MACHINE
// Owner: Weekday selection of indexed calendar intent.
//
// Calendar resolution owns weekday identity.
// Calendar recurrence owns occurrence dates.
// Selection does not redefine anchors or indexes.
// Civil resolution follows selection.

use super::{
    CalendarRecurrence,
    CalendarRecurrenceError,
};

use super::super::resolution::calendar::{
    CalendarDate,
    CalendarError,
    calendar_details,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekdaySelectorError {
    EmptySelection,
    InvalidWeekday,
    InvalidOrdinal,
}

/// ISO weekday membership with an optional ordinal
/// within the occurrence's own calendar month.
///
/// Positive ordinals count from the beginning.
/// Negative ordinals count from the end.
///
/// An ordinal applies independently to each
/// selected weekday.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekdaySelector {
    mask: u8,
    month_ordinal: Option<i8>,
}

impl WeekdaySelector {
    pub fn new(
        weekdays: &[u8],
        month_ordinal: Option<i8>,
    ) -> Result<Self, WeekdaySelectorError> {
        if weekdays.is_empty() {
            return Err(
                WeekdaySelectorError::EmptySelection
            );
        }

        let mut mask = 0u8;

        for &weekday in weekdays {
            if !(1..=7).contains(&weekday) {
                return Err(
                    WeekdaySelectorError::InvalidWeekday
                );
            }

            mask |= 1u8 << (weekday - 1);
        }

        if let Some(ordinal) = month_ordinal {
            if ordinal == 0
                || !(-5..=5).contains(&ordinal)
            {
                return Err(
                    WeekdaySelectorError::InvalidOrdinal
                );
            }
        }

        Ok(Self {
            mask,
            month_ordinal,
        })
    }

    pub const fn month_ordinal(self) -> Option<i8> {
        self.month_ordinal
    }

    pub fn contains_weekday(self, weekday: u8) -> bool {
        (1..=7).contains(&weekday)
            && self.mask & (1u8 << (weekday - 1)) != 0
    }

    pub fn matches(
        self,
        date: CalendarDate,
    ) -> Result<bool, CalendarError> {
        let details = calendar_details(date)?;

        if !self.contains_weekday(details.weekday_iso) {
            return Ok(false);
        }

        let Some(ordinal) = self.month_ordinal else {
            return Ok(true);
        };

        // This is ordinal membership, not weekday
        // or calendar arithmetic.
        let actual = if ordinal > 0 {
            ((date.day - 1) / 7 + 1) as i8
        } else {
            -(
                ((details.days_in_month - date.day)
                    / 7 + 1) as i8
            )
        };

        Ok(actual == ordinal)
    }
}

/// Distinguish invalid calendar dates from valid
/// dates excluded by weekday selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarSelection {
    SkippedCalendarDate,
    ExcludedWeekday(CalendarDate),
    Selected(CalendarDate),
}

/// Resolve the original indexed date, then apply
/// explicit selection without renumbering.
pub fn select_calendar_occurrence(
    rule: CalendarRecurrence,
    index: i64,
    selector: Option<WeekdaySelector>,
) -> Result<CalendarSelection, CalendarRecurrenceError> {
    let Some(date) = rule.occurrence(index)? else {
        return Ok(
            CalendarSelection::SkippedCalendarDate
        );
    };

    if let Some(selector) = selector {
        if !selector.matches(date)? {
            return Ok(
                CalendarSelection::ExcludedWeekday(date)
            );
        }
    }

    Ok(CalendarSelection::Selected(date))
}
