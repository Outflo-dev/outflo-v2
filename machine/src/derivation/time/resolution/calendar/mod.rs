// OUTFLŌ — THE MACHINE
// Owner: Calendar resolution
//
// Mathematical implementation: ICU4X 2.4.0
// https://github.com/unicode-org/icu4x
//
// Calendar dates identify days independently of UTC.
// Atomic resolution remains owned by UTC and TAI.
//
// Calendar calculations are not claims about the
// historical adoption of a calendar or local observation.

use icu_calendar::Date;
use icu_calendar::cal::{AnyCalendar, AnyCalendarKind};
use icu_calendar::types::{Month, RataDie, YearInfo, YearInput};

use super::super::Instant;

use super::utc::{
    UtcClockTime,
    UtcError,
    resolve_utc_clock,
    project_utc_clock_nearest_nanosecond,
};

// Rata Die 719163 = MJD 40587 = 1970-01-01.
const RD_MINUS_MJD: i64 = 678_576;

// Initial explicit computational envelope:
// proleptic Gregorian 0001-01-01 through 3000-12-31.
const MIN_RD: i64 = 1;
const MAX_RD: i64 = 1_095_727;

pub const CALENDAR_IMPLEMENTATION: &str =
    "icu_calendar 2.4.0";

macro_rules! calendar_kinds {
    ($($kind:ident),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum CalendarKind {
            $($kind),+
        }

        pub const SUPPORTED_CALENDARS: &[CalendarKind] = &[
            $(CalendarKind::$kind),+
        ];

        impl CalendarKind {
            fn implementation(self) -> AnyCalendar {
                AnyCalendar::new(match self {
                    $(Self::$kind => AnyCalendarKind::$kind),+
                })
            }
        }
    };
}

calendar_kinds!(
    Iso,
    Gregorian,
    Julian,
    Buddhist,
    Chinese,
    Dangi,
    Coptic,
    Ethiopian,
    EthiopianAmeteAlem,
    Hebrew,
    Indian,
    HijriTabularTypeIIFriday,
    HijriTabularTypeIIThursday,
    HijriSimulatedMecca,
    HijriUmmAlQura,
    Japanese,
    Persian,
    Roc,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDate {
    pub calendar: CalendarKind,
    pub extended_year: i32,
    pub month_number: u8,
    pub leap_month: bool,
    pub day: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarYear {
    Era {
        code: String,
        year: i32,
    },
    Cyclic {
        year: u8,
        related_iso: i32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarDetails {
    pub date: CalendarDate,
    pub year: CalendarYear,
    pub month_ordinal: u8,
    pub weekday_iso: u8,
    pub days_in_month: u8,
    pub days_in_year: u16,
    pub months_in_year: u8,
    pub leap_year: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarClockTime {
    pub date: CalendarDate,
    pub clock_nanosecond_of_day: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarError {
    OutsideCalendarRange,
    InvalidDate,
    InvalidEra,
    UnsupportedYearRepresentation,
    Utc(UtcError),
}

impl From<UtcError> for CalendarError {
    fn from(error: UtcError) -> Self {
        Self::Utc(error)
    }
}

fn validate_rd(rd: i64) -> Result<i64, CalendarError> {
    if !(MIN_RD..=MAX_RD).contains(&rd) {
        return Err(CalendarError::OutsideCalendarRange);
    }

    Ok(rd)
}

fn build_month(
    number: u8,
    leap: bool,
) -> Result<Month, CalendarError> {
    if !(1..=13).contains(&number) {
        return Err(CalendarError::InvalidDate);
    }

    Ok(if leap {
        Month::leap(number)
    } else {
        Month::new(number)
    })
}

fn build_date(
    date: CalendarDate,
) -> Result<Date<AnyCalendar>, CalendarError> {
    let month =
        build_month(date.month_number, date.leap_month)?;

    let resolved = Date::try_new(
        date.extended_year.into(),
        month,
        date.day,
        date.calendar.implementation(),
    ).map_err(|_| CalendarError::InvalidDate)?;

    validate_rd(resolved.to_rata_die().to_i64_date())?;

    // Reject any normalization or substitution.
    if resolved.year().extended_year() != date.extended_year
        || resolved.month().to_input() != month
        || resolved.day_of_month().0 != date.day
    {
        return Err(CalendarError::InvalidDate);
    }

    Ok(resolved)
}

fn extract_date(
    date: &Date<AnyCalendar>,
    calendar: CalendarKind,
) -> CalendarDate {
    let month = date.month().to_input();

    CalendarDate {
        calendar,
        extended_year: date.year().extended_year(),
        month_number: month.number(),
        leap_month: month.is_leap(),
        day: date.day_of_month().0,
    }
}

pub fn calendar_date_to_mjd(
    date: CalendarDate,
) -> Result<i64, CalendarError> {
    let resolved = build_date(date)?;

    Ok(
        resolved.to_rata_die().to_i64_date()
        - RD_MINUS_MJD
    )
}

pub fn calendar_date_from_mjd(
    mjd: i64,
    calendar: CalendarKind,
) -> Result<CalendarDate, CalendarError> {
    let rd = mjd.checked_add(RD_MINUS_MJD)
        .ok_or(CalendarError::OutsideCalendarRange)?;

    let rd = RataDie::new(validate_rd(rd)?);

    let date =
        Date::from_rata_die(rd, calendar.implementation());

    if date.to_rata_die() != rd {
        return Err(CalendarError::OutsideCalendarRange);
    }

    let projected = extract_date(&date, calendar);

    if calendar_date_to_mjd(projected)? != mjd {
        return Err(CalendarError::InvalidDate);
    }

    Ok(projected)
}

pub fn calendar_date_from_era(
    calendar: CalendarKind,
    era: &str,
    year: i32,
    month_number: u8,
    leap_month: bool,
    day: u8,
) -> Result<CalendarDate, CalendarError> {
    let month = build_month(month_number, leap_month)?;

    let date = Date::try_new(
        YearInput::EraYear(era, year),
        month,
        day,
        calendar.implementation(),
    ).map_err(|_| CalendarError::InvalidDate)?;

    validate_rd(date.to_rata_die().to_i64_date())?;

    match date.year() {
        YearInfo::Era(info)
            if info.era.as_str() == era
                && info.year == year => {}

        _ => return Err(CalendarError::InvalidEra),
    }

    if date.month().to_input() != month
        || date.day_of_month().0 != day
    {
        return Err(CalendarError::InvalidDate);
    }

    Ok(extract_date(&date, calendar))
}

pub fn calendar_details(
    date: CalendarDate,
) -> Result<CalendarDetails, CalendarError> {
    let resolved = build_date(date)?;

    let year = match resolved.year() {
        YearInfo::Era(info) => CalendarYear::Era {
            code: info.era.as_str().to_owned(),
            year: info.year,
        },

        YearInfo::Cyclic(info) => CalendarYear::Cyclic {
            year: info.year,
            related_iso: info.related_iso,
        },

        _ => return Err(
            CalendarError::UnsupportedYearRepresentation
        ),
    };

    Ok(CalendarDetails {
        date,
        year,
        month_ordinal: resolved.month().ordinal,
        weekday_iso: resolved.weekday() as u8,
        days_in_month: resolved.days_in_month(),
        days_in_year: resolved.days_in_year(),
        months_in_year: resolved.months_in_year(),
        leap_year: resolved.is_in_leap_year(),
    })
}

pub fn resolve_calendar_clock(
    clock: CalendarClockTime,
) -> Result<Instant, CalendarError> {
    let mjd = calendar_date_to_mjd(clock.date)?;

    Ok(resolve_utc_clock(UtcClockTime {
        mjd,
        clock_nanosecond_of_day:
            clock.clock_nanosecond_of_day,
    })?)
}

/// Explicit UTC-based, nearest-nanosecond projection.
/// Local civil time will be resolved separately.
pub fn project_calendar_clock_nearest_nanosecond(
    instant: Instant,
    calendar: CalendarKind,
) -> Result<CalendarClockTime, CalendarError> {
    let utc =
        project_utc_clock_nearest_nanosecond(instant)?;

    Ok(CalendarClockTime {
        date: calendar_date_from_mjd(utc.mjd, calendar)?,
        clock_nanosecond_of_day:
            utc.clock_nanosecond_of_day,
    })
}

pub mod arithmetic;

pub use arithmetic::{
    CalendarComponent,
    CalendarDifference,
    CalendarDifferenceError,
    CALENDAR_DIFFERENCE_UNITS,
    apply_calendar_components,
    calendar_difference,
};
