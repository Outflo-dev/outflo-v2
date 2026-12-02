// OUTFLŌ — THE MACHINE
// Owner: Calendar arithmetic
//
// Calendar periods are not fixed SI durations.

use icu_calendar::options::{
    DateAddOptions,
    Overflow,
};

use icu_calendar::types::DateDuration;

use super::{
    CalendarDate,
    CalendarKind,
    CalendarError,
    build_date,
    extract_date,
    validate_rd,
    calendar_date_to_mjd,
    calendar_date_from_mjd,
    calendar_details,
    RD_MINUS_MJD,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarUnit {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarOverflow {
    Reject,
    Constrain,
}

/// Start inclusive, end exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarPeriod {
    pub start_mjd: i64,
    pub end_mjd: i64,
}

impl CalendarPeriod {
    pub fn days(self) -> i64 {
        self.end_mjd - self.start_mjd
    }
}

pub fn add_calendar_units(
    date: CalendarDate,
    unit: CalendarUnit,
    amount: i32,
    overflow: CalendarOverflow,
) -> Result<CalendarDate, CalendarError> {
    let resolved = build_date(date)?;

    let limit = match unit {
        CalendarUnit::Day => 1_100_000,
        CalendarUnit::Week => 160_000,
        CalendarUnit::Month => 60_000,
        CalendarUnit::Year => 4_000,
    };

    if amount.unsigned_abs() > limit {
        return Err(CalendarError::OutsideCalendarRange);
    }

    let duration = match unit {
        CalendarUnit::Day =>
            DateDuration::for_days(amount),
        CalendarUnit::Week =>
            DateDuration::for_weeks(amount),
        CalendarUnit::Month =>
            DateDuration::for_months(amount),
        CalendarUnit::Year =>
            DateDuration::for_years(amount),
    };

    let mut options = DateAddOptions::default();

    options.overflow = Some(match overflow {
        CalendarOverflow::Reject => Overflow::Reject,
        CalendarOverflow::Constrain => Overflow::Constrain,
    });

    let result = resolved
        .try_added_with_options(duration, options)
        .map_err(|_| CalendarError::InvalidDate)?;

    validate_rd(result.to_rata_die().to_i64_date())?;

    let projected = extract_date(&result, date.calendar);

    if calendar_date_to_mjd(projected)?
        != result.to_rata_die().to_i64_date() - RD_MINUS_MJD
    {
        return Err(CalendarError::InvalidDate);
    }

    Ok(projected)
}

pub fn calendar_day_difference(
    first: CalendarDate,
    second: CalendarDate,
) -> Result<i64, CalendarError> {
    Ok(
        calendar_date_to_mjd(second)?
        - calendar_date_to_mjd(first)?
    )
}

fn period(
    date: CalendarDate,
    days_before: i64,
    length: i64,
) -> Result<CalendarPeriod, CalendarError> {
    let mjd = calendar_date_to_mjd(date)?;

    let start = mjd - days_before;
    let end = start + length;

    validate_rd(start + RD_MINUS_MJD)?;
    validate_rd(end - 1 + RD_MINUS_MJD)?;

    Ok(CalendarPeriod {
        start_mjd: start,
        end_mjd: end,
    })
}

pub fn calendar_week_period(
    date: CalendarDate,
    first_weekday_iso: u8,
) -> Result<CalendarPeriod, CalendarError> {
    if !(1..=7).contains(&first_weekday_iso) {
        return Err(CalendarError::InvalidDate);
    }

    let weekday =
        calendar_details(date)?.weekday_iso;

    let preceding = (
        i64::from(weekday)
        - i64::from(first_weekday_iso)
    ).rem_euclid(7);

    period(date, preceding, 7)
}

pub fn calendar_month_period(
    date: CalendarDate,
) -> Result<CalendarPeriod, CalendarError> {
    let resolved = build_date(date)?;

    period(
        date,
        i64::from(date.day) - 1,
        i64::from(resolved.days_in_month()),
    )
}

pub fn calendar_year_period(
    date: CalendarDate,
) -> Result<CalendarPeriod, CalendarError> {
    let resolved = build_date(date)?;

    period(
        date,
        i64::from(resolved.day_of_year().0) - 1,
        i64::from(resolved.days_in_year()),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsoWeekDate {
    pub year: i32,
    pub week: u8,
    pub weekday: u8,
}

fn iso_january_fourth(year: i32) -> CalendarDate {
    CalendarDate {
        calendar: CalendarKind::Iso,
        extended_year: year,
        month_number: 1,
        leap_month: false,
        day: 4,
    }
}

pub fn project_iso_week_date(
    date: CalendarDate,
) -> Result<IsoWeekDate, CalendarError> {
    let mjd = calendar_date_to_mjd(date)?;
    let weekday = calendar_details(date)?.weekday_iso;

    let thursday = mjd + 4 - i64::from(weekday);

    let year = calendar_date_from_mjd(
        thursday,
        CalendarKind::Iso,
    )?.extended_year;

    let first_week = calendar_week_period(
        iso_january_fourth(year),
        1,
    )?;

    let week = (mjd - first_week.start_mjd) / 7 + 1;

    Ok(IsoWeekDate {
        year,
        week: week as u8,
        weekday,
    })
}

pub fn resolve_iso_week_date(
    week: IsoWeekDate,
) -> Result<CalendarDate, CalendarError> {
    if !(1..=53).contains(&week.week)
        || !(1..=7).contains(&week.weekday)
    {
        return Err(CalendarError::InvalidDate);
    }

    let first = calendar_week_period(
        iso_january_fourth(week.year),
        1,
    )?;

    let mjd = first.start_mjd
        + (i64::from(week.week) - 1) * 7
        + i64::from(week.weekday) - 1;

    let date = calendar_date_from_mjd(
        mjd,
        CalendarKind::Iso,
    )?;

    if project_iso_week_date(date)? != week {
        return Err(CalendarError::InvalidDate);
    }

    Ok(date)
}

mod difference;

pub use difference::{
    CalendarComponent,
    CalendarDifference,
    CalendarDifferenceError,
    CALENDAR_DIFFERENCE_UNITS,
    apply_calendar_components,
    calendar_difference,
};
