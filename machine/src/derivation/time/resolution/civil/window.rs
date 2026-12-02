// OUTFLŌ — THE MACHINE
// Owner: Civil calendar window membership.
//
// A civil period may occupy zero, one, or multiple
// disjoint intervals of canonical Time.
//
// Calendar owns date relationships.
// Civil reference data owns offset transitions.
// UTC owns the atomic resolution of UTC boundaries.
// Interval owns canonical interval mathematics.
//
// Do not assume that two local midnights define
// the complete membership of a civil period.

use jiff::{
    Timestamp,
    tz::{self, Offset},
};

use super::super::{
    ResolutionError,

    calendar::{
        CalendarDate,
        CalendarKind,
        CalendarError,
        calendar_date_to_mjd,
        calendar_date_from_mjd,
    },

    utc::{
        UtcError,
        UtcClockTime,
        resolve_utc_clock,
    },

    utc_tai::{
        UNIX_EPOCH_MJD,
        FIRST_UTC_MJD,
        END_UTC_MJD,
        tai_at_utc_midnight,
    },
};

use super::super::super::{
    Instant,
    resolve_si_nanoseconds,

    interval::{
        Interval,
        IntervalError,
        CoordinateSet,
    },

    quantity::Duration,
};

const SECONDS_PER_DAY: i64 = 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowError {
    CivilProjection(super::CivilError),
    AnchorOutsideMembership,
    InvalidPeriod,
    UnknownTimezone,
    OutsideReferenceRange,
    OutsideCivilRange,
    Calendar(CalendarError),
    Utc(UtcError),
    Interval(IntervalError),
}

impl From<CalendarError> for WindowError {
    fn from(error: CalendarError) -> Self {
        Self::Calendar(error)
    }
}

impl From<UtcError> for WindowError {
    fn from(error: UtcError) -> Self {
        Self::Utc(error)
    }
}

impl From<IntervalError> for WindowError {
    fn from(error: IntervalError) -> Self {
        Self::Interval(error)
    }
}

/// Resolved membership of a civil calendar period.
///
/// Local calendar boundaries are half-open MJD dates.
/// Atomic membership may comprise disjoint intervals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CivilWindow {
    calendar: CalendarKind,
    timezone: String,
    start_mjd: i64,
    end_mjd: i64,
    intervals: Vec<Interval>,
}

impl CivilWindow {
    pub const fn calendar(&self) -> CalendarKind {
        self.calendar
    }

    pub fn timezone(&self) -> &str {
        &self.timezone
    }

    pub const fn local_period(&self) -> (i64, i64) {
        (self.start_mjd, self.end_mjd)
    }

    pub fn intervals(&self) -> &[Interval] {
        &self.intervals
    }

    pub fn is_empty(&self) -> bool {
        self.intervals.is_empty()
    }

    pub fn contains(&self, instant: Instant) -> bool {
        let index = self.intervals.partition_point(
            |interval| interval.start() <= instant
        );

        index != 0
            && self.intervals[index - 1].contains(instant)
    }

    pub fn membership(&self) -> CoordinateSet {
        CoordinateSet::from_intervals(&self.intervals)
    }

    /// Sum only occupied elapsed time.
    ///
    /// Gaps between disjoint intervals do not participate.
    pub fn duration(&self) -> Duration {
        self.intervals.iter().fold(
            Duration::ZERO,
            |total, interval| {
                total.checked_add(interval.duration())
                    .expect("disjoint canonical intervals")
            }
        )
    }
}

fn nominal_seconds(mjd: i64) -> Result<i64, WindowError> {
    mjd.checked_sub(UNIX_EPOCH_MJD)
        .and_then(|days| {
            days.checked_mul(SECONDS_PER_DAY)
        })
        .ok_or(WindowError::OutsideCivilRange)
}

/// Resolve a whole nominal UTC second boundary.
///
/// A terminal reference midnight is valid as an
/// exclusive boundary, but does not establish
/// coverage of the following UTC day.
///
/// Historical fractional clock adjustments continue
/// to use the existing UTC resolution policy.
fn resolve_boundary(
    seconds: i64,
) -> Result<Instant, WindowError> {
    let mjd = seconds.div_euclid(SECONDS_PER_DAY)
        .checked_add(UNIX_EPOCH_MJD)
        .ok_or(WindowError::OutsideCivilRange)?;

    let second_of_day =
        seconds.rem_euclid(SECONDS_PER_DAY);

    if second_of_day == 0 {
        let offset = tai_at_utc_midnight(mjd)
            .map_err(UtcError::from)?;

        return resolve_si_nanoseconds(offset)
            .ok_or(WindowError::Utc(
                ResolutionError::OutsideAbstractTime.into()
            ));
    }

    Ok(resolve_utc_clock(UtcClockTime {
        mjd,

        clock_nanosecond_of_day:
            second_of_day as u64 * 1_000_000_000,
    })?)
}

/// Resolve one civil calendar date.
pub fn civil_day_window(
    date: CalendarDate,
    timezone: &str,
) -> Result<CivilWindow, WindowError> {
    let start = calendar_date_to_mjd(date)?;

    civil_period_window(
        date.calendar,
        start,
        start + 1,
        timezone,
    )
}

/// Resolve any positive local calendar date period.
///
/// For each constant-offset UTC segment, intersect
/// its corresponding local date range with the
/// requested calendar period.
///
/// Resolve only the resulting UTC boundaries.
/// Adjacent occupied intervals are merged.
///
/// Missing reference coverage is rejected rather
/// than silently truncating the requested period.
pub fn civil_period_window(
    calendar: CalendarKind,
    start_mjd: i64,
    end_mjd: i64,
    timezone: &str,
) -> Result<CivilWindow, WindowError> {
    if start_mjd >= end_mjd {
        return Err(WindowError::InvalidPeriod);
    }

    calendar_date_from_mjd(start_mjd, calendar)?;
    calendar_date_from_mjd(end_mjd - 1, calendar)?;

    let zone = tz::db().get(timezone)
        .map_err(|_| WindowError::UnknownTimezone)?;

    let local_start = nominal_seconds(start_mjd)?;
    let local_end = nominal_seconds(end_mjd)?;

    // Search every possible UTC position given
    // the time-zone offset domain.
    let padding = i64::from(Offset::MAX.seconds())
        .max(i64::from(Offset::MIN.seconds()).abs());

    let lower = local_start
        .checked_sub(padding)
        .ok_or(WindowError::OutsideCivilRange)?;

    let upper = local_end
        .checked_add(padding)
        .ok_or(WindowError::OutsideCivilRange)?;

    let first = Timestamp::from_second(lower)
        .map_err(|_| WindowError::OutsideCivilRange)?;

    let mut transitions = zone.following(first);

    let mut cursor = lower;

    let mut intervals: Vec<Interval> = Vec::new();

    loop {
        let segment_end = transitions.next()
            .map(|transition| {
                transition.timestamp().as_second()
            })
            .unwrap_or(upper)
            .min(upper);

        if segment_end <= cursor {
            return Err(WindowError::OutsideCivilRange);
        }

        let timestamp = Timestamp::from_second(cursor)
            .map_err(|_| WindowError::OutsideCivilRange)?;

        let offset = i64::from(
            zone.to_offset(timestamp).seconds()
        );

        let start = cursor.max(local_start - offset);

        let end = segment_end.min(local_end - offset);

        if start < end {
            let interval = Interval::new(
                resolve_boundary(start)?,
                resolve_boundary(end)?,
            )?;

            if let Some(previous) = intervals.last_mut() {
                if previous.end() == interval.start() {
                    *previous = Interval::new(
                        previous.start(),
                        interval.end(),
                    )?;
                } else {
                    intervals.push(interval);
                }
            } else {
                intervals.push(interval);
            }
        }

        if segment_end == upper {
            break;
        }

        cursor = segment_end;
    }

    // An empty date is a valid result only when
    // the reference establishes its nonexistence.
    //
    // Conservatively reject empty periods whose
    // search envelope extends outside coverage.
    if intervals.is_empty()
        && (
            lower < nominal_seconds(FIRST_UTC_MJD)?
            || upper > nominal_seconds(END_UTC_MJD)?
        )
    {
        return Err(WindowError::OutsideReferenceRange);
    }

    Ok(CivilWindow {
        calendar,
        timezone: timezone.to_owned(),
        start_mjd,
        end_mjd,
        intervals,
    })
}

mod period;

pub use period::{
    CivilPeriodKind,
    civil_calendar_window,
    civil_calendar_window_at,
};
