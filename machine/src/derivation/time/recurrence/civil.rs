// OUTFLŌ — THE MACHINE
// Owner: Resolution of recurring civil intent.
//
// Calendar recurrence owns occurrence dates.
// Civil resolution owns local clock relationships.
//
// Missing dates, missing local clock readings,
// and ambiguous local clock readings remain distinct.

use super::{
    CalendarRecurrence,
    CalendarRecurrenceError,
    WeekdaySelector,
    CalendarDateExclusions,
    CalendarSelection,
    select_calendar_occurrence,
};

use super::super::{
    Instant,
    quantity::FixedUnit,

    resolution::calendar::CalendarDate,

    resolution::civil::{
        CivilClockTime,
        CivilResolution,
        CivilError,
        resolve_civil_clock,
        resolve_civil_gap,
        CivilGap,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapPolicy {
    Reject,
    Skip,
    ShiftForward,
    ShiftBackward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldPolicy {
    Reject,
    Earlier,
    Later,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CivilOccurrence {
    SkippedCalendarDate,
    SkippedWeekday(CalendarDate),
    SkippedExcludedDate(CalendarDate),
    SkippedGap,
    Unique(Instant),
    ShiftedForward(CivilGap),
    ShiftedBackward(CivilGap),

    Ambiguous {
        earlier: Instant,
        later: Instant,
        selection: FoldPolicy,
    },
}

impl CivilOccurrence {
    /// Return the selected canonical occurrences.
    ///
    /// Ambiguous source evidence remains preserved
    /// in the original CivilOccurrence.
    pub fn selected(self) -> Vec<Instant> {
        match self {
            Self::SkippedCalendarDate
            | Self::SkippedWeekday(_)
            | Self::SkippedExcludedDate(_)
            | Self::SkippedGap => Vec::new(),

            Self::Unique(instant) => vec![instant],

            Self::ShiftedForward(gap) => vec![gap.forward],

            Self::ShiftedBackward(gap) => vec![gap.backward],

            Self::Ambiguous {
                earlier,
                later,
                selection,
            } => match selection {
                FoldPolicy::Earlier => vec![earlier],
                FoldPolicy::Later => vec![later],
                FoldPolicy::Both => vec![earlier, later],
                FoldPolicy::Reject => Vec::new(),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CivilRecurrenceError {
    InvalidClock,
    NonexistentClock,
    AmbiguousClock,
    Calendar(CalendarRecurrenceError),
    Civil(CivilError),
}

impl From<CalendarRecurrenceError> for CivilRecurrenceError {
    fn from(error: CalendarRecurrenceError) -> Self {
        Self::Calendar(error)
    }
}

impl From<CivilError> for CivilRecurrenceError {
    fn from(error: CivilError) -> Self {
        Self::Civil(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CivilRecurrence {
    calendar: CalendarRecurrence,
    nanosecond_of_day: u64,
    inserted_second: bool,
    timezone: String,
    gap: GapPolicy,
    fold: FoldPolicy,
    weekdays: Option<WeekdaySelector>,
    excluded_dates: CalendarDateExclusions,
}

impl CivilRecurrence {
    pub fn new(
        calendar: CalendarRecurrence,
        nanosecond_of_day: u64,
        inserted_second: bool,
        timezone: &str,
        gap: GapPolicy,
        fold: FoldPolicy,
    ) -> Result<Self, CivilRecurrenceError> {
        if u128::from(nanosecond_of_day)
            >= FixedUnit::FixedDay.nanoseconds()
        {
            return Err(CivilRecurrenceError::InvalidClock);
        }

        jiff::tz::db().get(timezone)
            .map_err(|_| {
                CivilRecurrenceError::Civil(
                    CivilError::UnknownTimezone
                )
            })?;

        Ok(Self {
            calendar,
            nanosecond_of_day,
            inserted_second,
            timezone: timezone.to_owned(),
            gap,
            fold,
            weekdays: None,
            excluded_dates: CalendarDateExclusions::default(),
        })
    }

    /// Attach explicit weekday selection without
    /// changing the original recurrence anchor.
    pub fn with_weekdays(
        mut self,
        selector: WeekdaySelector,
    ) -> Self {
        self.weekdays = Some(selector);
        self
    }

    pub const fn weekdays(
        &self,
    ) -> Option<WeekdaySelector> {
        self.weekdays
    }

    /// Attach explicit intended-date exclusions.
    /// The original anchor and indexes remain intact.
    pub fn with_excluded_dates(
        mut self,
        exclusions: CalendarDateExclusions,
    ) -> Self {
        self.excluded_dates = exclusions;
        self
    }

    pub fn excluded_dates(
        &self,
    ) -> &CalendarDateExclusions {
        &self.excluded_dates
    }

    pub const fn calendar(&self) -> CalendarRecurrence {
        self.calendar
    }

    pub fn timezone(&self) -> &str {
        &self.timezone
    }

    pub const fn clock(&self) -> (u64, bool) {
        (self.nanosecond_of_day, self.inserted_second)
    }

    pub const fn policies(&self) -> (GapPolicy, FoldPolicy) {
        (self.gap, self.fold)
    }

    /// Resolve one occurrence using the available
    /// scientific and civil reference coverage.
    pub fn occurrence(
        &self,
        index: i64,
    ) -> Result<CivilOccurrence, CivilRecurrenceError> {
        let date = match select_calendar_occurrence(
            self.calendar,
            index,
            self.weekdays,
        )? {
            CalendarSelection::SkippedCalendarDate => {
                return Ok(
                    CivilOccurrence::SkippedCalendarDate
                );
            }

            CalendarSelection::ExcludedWeekday(date) => {
                return Ok(
                    CivilOccurrence::SkippedWeekday(date)
                );
            }

            CalendarSelection::Selected(date) => date,
        };

        if !self.excluded_dates.is_empty()
            && self.excluded_dates.contains(date)
                .map_err(CalendarRecurrenceError::from)?
        {
            return Ok(
                CivilOccurrence::SkippedExcludedDate(date)
            );
        }

        let clock = CivilClockTime {
            date,
            nanosecond_of_day: self.nanosecond_of_day,
            inserted_second: self.inserted_second,
        };

        match resolve_civil_clock(clock, &self.timezone)? {
            CivilResolution::Unique(instant) => {
                Ok(CivilOccurrence::Unique(instant))
            }

            CivilResolution::Nonexistent => {
                match self.gap {
                    GapPolicy::Reject => {
                        Err(CivilRecurrenceError::NonexistentClock)
                    }

                    GapPolicy::Skip => {
                        Ok(CivilOccurrence::SkippedGap)
                    }

                    GapPolicy::ShiftForward
                    | GapPolicy::ShiftBackward => {
                        let requested = CivilClockTime {
                            date,
                            nanosecond_of_day: self.nanosecond_of_day,
                            inserted_second: self.inserted_second,
                        };

                        let gap = resolve_civil_gap(
                            requested,
                            &self.timezone,
                        )?.ok_or(
                            CivilRecurrenceError::NonexistentClock
                        )?;

                        if self.gap == GapPolicy::ShiftForward {
                            Ok(CivilOccurrence::ShiftedForward(gap))
                        } else {
                            Ok(CivilOccurrence::ShiftedBackward(gap))
                        }
                    }
                }
            }

            CivilResolution::Ambiguous {
                earlier,
                later,
            } => {
                if self.fold == FoldPolicy::Reject {
                    return Err(
                        CivilRecurrenceError::AmbiguousClock
                    );
                }

                Ok(CivilOccurrence::Ambiguous {
                    earlier,
                    later,
                    selection: self.fold,
                })
            }
        }
    }
}
