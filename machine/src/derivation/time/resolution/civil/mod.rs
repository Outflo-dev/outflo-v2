// OUTFLŌ — THE MACHINE
// Owner: International civil-time resolution
//
// Rule implementation: Jiff 0.2.38
// Reference data: jiff-tzdb 0.1.10 / IANA 2026f
//
// https://www.iana.org/time-zones
// https://github.com/BurntSushi/jiff
//
// Atomic mathematics remains owned by TAI and UTC.
// Calendar mathematics remains owned by Calendar.
// Nominal timestamps are an internal rule interface,
// never canonical Machine coordinates.

use jiff::{
    Timestamp,
    civil::DateTime,
    tz::{TimeZone, TimeZoneDatabase},
};

use super::super::Instant;

use super::calendar::{
    CalendarDate,
    CalendarKind,
    CalendarError,
    calendar_date_to_mjd,
    calendar_date_from_mjd,
};

use super::utc::{
    UtcClockTime,
    UtcError,
    NOMINAL_DAY_NS,
    resolve_utc_clock,
    project_utc_clock_nearest_nanosecond,
};

use super::utc_tai::UNIX_EPOCH_MJD;

const SECOND_NS: u64 = 1_000_000_000;
const DAY_NS: u64 = NOMINAL_DAY_NS as u64;

pub const CIVIL_IMPLEMENTATION: &str =
    "jiff 0.2.38";

pub fn timezone_database_version() -> Option<&'static str> {
    jiff_tzdb::VERSION
}

pub fn supported_timezones()
    -> impl Iterator<Item = &'static str>
{
    jiff_tzdb::available()
}

/// An international local clock reading.
///
/// inserted_second distinguishes an inserted UTC
/// interval from the ordinary preceding second.
///
/// The preceding nominal second is carried in
/// nanosecond_of_day. The flag preserves the insertion
/// without assuming every historical offset was an
/// integral number of minutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilClockTime {
    pub date: CalendarDate,
    pub nanosecond_of_day: u64,
    pub inserted_second: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CivilProjection {
    pub clock: CivilClockTime,
    pub timezone: String,
    pub offset_seconds: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CivilResolution {
    Unique(Instant),

    Ambiguous {
        earlier: Instant,
        later: Instant,
    },

    Nonexistent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CivilError {
    UnknownTimezone,
    InvalidLocalClock,
    OutsideCivilRange,
    Calendar(CalendarError),
    Utc(UtcError),
}

impl From<CalendarError> for CivilError {
    fn from(error: CalendarError) -> Self {
        Self::Calendar(error)
    }
}

impl From<UtcError> for CivilError {
    fn from(error: UtcError) -> Self {
        Self::Utc(error)
    }
}

fn timezone(name: &str) -> Result<TimeZone, CivilError> {
    TimeZoneDatabase::bundled()
        .get(name)
        .map_err(|_| CivilError::UnknownTimezone)
}

/// Bridge the UTC owner's clock representation
/// into the nominal time-zone rule interface.
fn nominal_timestamp(
    utc: UtcClockTime,
) -> Result<(Timestamp, bool), CivilError> {
    let inserted =
        utc.clock_nanosecond_of_day >= DAY_NS;

    let position = if inserted {
        utc.clock_nanosecond_of_day - SECOND_NS
    } else {
        utc.clock_nanosecond_of_day
    };

    let nominal =
        (i128::from(utc.mjd)
            - i128::from(UNIX_EPOCH_MJD))
        * i128::from(DAY_NS)
        + i128::from(position);

    let timestamp =
        Timestamp::from_nanosecond(nominal)
            .map_err(|_| CivilError::OutsideCivilRange)?;

    Ok((timestamp, inserted))
}

fn resolve_nominal_timestamp(
    timestamp: Timestamp,
    inserted: bool,
) -> Result<Option<Instant>, CivilError> {
    let nominal = timestamp.as_nanosecond();

    let day = nominal.div_euclid(i128::from(DAY_NS));

    let mjd = i64::try_from(
        day + i128::from(UNIX_EPOCH_MJD)
    ).map_err(|_| CivilError::OutsideCivilRange)?;

    let mut position =
        nominal.rem_euclid(i128::from(DAY_NS)) as u64;

    if inserted {
        // The insertion must follow the last nominal
        // second of the corresponding UTC day.
        if position < DAY_NS - SECOND_NS {
            return Ok(None);
        }

        position += SECOND_NS;
    }

    match resolve_utc_clock(UtcClockTime {
        mjd,
        clock_nanosecond_of_day: position,
    }) {
        Ok(instant) => Ok(Some(instant)),

        Err(UtcError::InvalidNanosecondOfDay) => {
            Ok(None)
        }

        Err(error) => Err(error.into()),
    }
}

fn local_datetime(
    clock: CivilClockTime,
) -> Result<DateTime, CivilError> {
    if clock.nanosecond_of_day >= DAY_NS {
        return Err(CivilError::InvalidLocalClock);
    }

    let mjd = calendar_date_to_mjd(clock.date)?;

    let gregorian = calendar_date_from_mjd(
        mjd,
        CalendarKind::Gregorian,
    )?;

    let seconds = clock.nanosecond_of_day / SECOND_NS;
    let fraction = clock.nanosecond_of_day % SECOND_NS;

    DateTime::new(
        i16::try_from(gregorian.extended_year)
            .map_err(|_| CivilError::OutsideCivilRange)?,
        gregorian.month_number as i8,
        gregorian.day as i8,
        (seconds / 3600) as i8,
        ((seconds / 60) % 60) as i8,
        (seconds % 60) as i8,
        fraction as i32,
    ).map_err(|_| CivilError::InvalidLocalClock)
}

/// Project Abstract Time into any supported local
/// calendar and time zone, at nearest-nanosecond precision.
pub fn project_civil_nearest_nanosecond(
    instant: Instant,
    calendar: CalendarKind,
    timezone_name: &str,
) -> Result<CivilProjection, CivilError> {
    let zone = timezone(timezone_name)?;

    let utc =
        project_utc_clock_nearest_nanosecond(instant)?;

    let (timestamp, inserted) =
        nominal_timestamp(utc)?;

    let local = zone.to_datetime(timestamp);
    let offset = zone.to_offset(timestamp);

    let gregorian = CalendarDate {
        calendar: CalendarKind::Gregorian,
        extended_year: i32::from(local.year()),
        month_number: local.month() as u8,
        leap_month: false,
        day: local.day() as u8,
    };

    let mjd = calendar_date_to_mjd(gregorian)?;

    let seconds =
        u64::from(local.hour() as u8) * 3600
        + u64::from(local.minute() as u8) * 60
        + u64::from(local.second() as u8);

    let clock = CivilClockTime {
        date: calendar_date_from_mjd(mjd, calendar)?,

        nanosecond_of_day:
            seconds * SECOND_NS
            + local.subsec_nanosecond() as u64,

        inserted_second: inserted,
    };

    Ok(CivilProjection {
        clock,
        timezone: timezone_name.to_owned(),
        offset_seconds: offset.seconds(),
    })
}

/// Resolve a local clock reading without silently
/// selecting between ambiguous civil-time candidates.
pub fn resolve_civil_clock(
    clock: CivilClockTime,
    timezone_name: &str,
) -> Result<CivilResolution, CivilError> {
    let zone = timezone(timezone_name)?;
    let local = local_datetime(clock)?;

    let earlier =
        zone.to_ambiguous_timestamp(local)
            .earlier()
            .map_err(|_| CivilError::OutsideCivilRange)?;

    let later =
        zone.to_ambiguous_timestamp(local)
            .later()
            .map_err(|_| CivilError::OutsideCivilRange)?;

    let resolve_candidate = |timestamp| {
        // A daylight-saving gap has no candidate that
        // reproduces the original local clock reading.
        if zone.to_datetime(timestamp) != local {
            return Ok(None);
        }

        resolve_nominal_timestamp(
            timestamp,
            clock.inserted_second,
        )
    };

    let first = resolve_candidate(earlier)?;

    let second = if earlier == later {
        first
    } else {
        resolve_candidate(later)?
    };

    Ok(match (first, second) {
        (None, None) => CivilResolution::Nonexistent,

        (Some(instant), None) |
        (None, Some(instant)) => {
            CivilResolution::Unique(instant)
        }

        (Some(first), Some(second)) if first == second => {
            CivilResolution::Unique(first)
        }

        (Some(first), Some(second)) => {
            CivilResolution::Ambiguous {
                earlier: first.min(second),
                later: first.max(second),
            }
        }
    })
}

/// Reference-derived displacement of nonexistent
/// civil clock readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilGap {
    pub backward: Instant,
    pub forward: Instant,
    pub nominal_seconds: u32,
}

pub fn resolve_civil_gap(
    clock: CivilClockTime,
    timezone_name: &str,
) -> Result<Option<CivilGap>, CivilError> {
    let zone = timezone(timezone_name)?;
    let local = local_datetime(clock)?;

    // Missing inserted seconds are not timezone gaps.
    if clock.inserted_second {
        return Ok(None);
    }

    let earlier = zone.to_ambiguous_timestamp(local)
        .earlier()
        .map_err(|_| CivilError::OutsideCivilRange)?;

    let later = zone.to_ambiguous_timestamp(local)
        .later()
        .map_err(|_| CivilError::OutsideCivilRange)?;

    // A gap must displace the requested reading
    // in both directions.
    if earlier == later
        || zone.to_datetime(earlier) >= local
        || zone.to_datetime(later) <= local
    {
        return Ok(None);
    }

    let displacement =
        later.as_nanosecond() - earlier.as_nanosecond();

    let second = i128::from(SECOND_NS);

    if displacement <= 0 || displacement % second != 0 {
        return Err(CivilError::OutsideCivilRange);
    }

    let nominal_seconds =
        u32::try_from(displacement / second)
            .map_err(|_| CivilError::OutsideCivilRange)?;

    let Some(backward) =
        resolve_nominal_timestamp(earlier, false)?
    else {
        return Ok(None);
    };

    let Some(forward) =
        resolve_nominal_timestamp(later, false)?
    else {
        return Ok(None);
    };

    Ok(Some(CivilGap {
        backward,
        forward,
        nominal_seconds,
    }))
}

mod window;

pub use window::{
    CivilWindow,
    WindowError,
    civil_day_window,
    civil_period_window,
};

pub use window::{
    CivilPeriodKind,
    civil_calendar_window,
    civil_calendar_window_at,
};

/// Conservative intended-date envelope for canonical
/// window membership.
///
/// Offset bounds belong to the timezone implementation.
/// Additional padding accommodates UTC clock adjustments
/// and nearest-nanosecond boundary projection.
///
/// This discovers candidates, not exact membership.
pub(crate) fn civil_candidate_day_bounds(
    first: Instant,
    last: Instant,
) -> Result<(i64, i64), CivilError> {
    use jiff::tz::Offset;

    if first > last {
        return Err(CivilError::OutsideCivilRange);
    }

    let first =
        project_utc_clock_nearest_nanosecond(first)?;

    let last =
        project_utc_clock_nearest_nanosecond(last)?;

    let maximum_offset = i64::from(
        Offset::MAX.seconds()
    ).abs().max(
        i64::from(Offset::MIN.seconds()).abs()
    );

    let day_seconds =
        (DAY_NS / SECOND_NS) as i64;

    let padding =
        maximum_offset / day_seconds
        + i64::from(
            maximum_offset % day_seconds != 0
        )
        + 1;

    let lower = first.mjd.min(last.mjd)
        .checked_sub(padding)
        .ok_or(CivilError::OutsideCivilRange)?;

    let upper = first.mjd.max(last.mjd)
        .checked_add(padding)
        .ok_or(CivilError::OutsideCivilRange)?;

    Ok((lower, upper))
}
