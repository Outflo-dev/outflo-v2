// OUTFLŌ — THE MACHINE
// Owner: Civil calendar window composition.
//
// Calendar arithmetic determines local boundaries.
// Civil Window resolves canonical membership.
//
// No independent calendar or temporal mathematics.

use super::{
    CivilWindow,
    WindowError,
    civil_day_window,
    civil_period_window,
};

use super::super::project_civil_nearest_nanosecond;

use super::super::super::calendar::{
    CalendarDate,
    CalendarKind,
};

use super::super::super::super::{
    Instant,
    quantity::{Duration, Rounding},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CivilPeriodKind {
    Day,

    Week {
        first_weekday_iso: u8,
    },

    Month,
    Year,
}

/// Resolve a complete calendar period containing
/// the supplied local calendar date.
pub fn civil_calendar_window(
    date: CalendarDate,
    period: CivilPeriodKind,
    timezone: &str,
) -> Result<CivilWindow, WindowError> {
    let boundaries = match period {
        CivilPeriodKind::Day => {
            return civil_day_window(date, timezone);
        }

        CivilPeriodKind::Week {
            first_weekday_iso,
        } => calendar_week_period(
            date,
            first_weekday_iso,
        )?,

        CivilPeriodKind::Month =>
            calendar_month_period(date)?,

        CivilPeriodKind::Year =>
            calendar_year_period(date)?,
    };

    civil_period_window(
        date.calendar,
        boundaries.start_mjd,
        boundaries.end_mjd,
        timezone,
    )
}

/// Resolve a complete calendar period containing
/// the original canonical Instant.
///
/// Civil projection uses nearest nanosecond.
/// Membership must be established against the
/// original coordinate, not its rounded display.
///
/// A projection immediately before a boundary may
/// round into the following calendar period.
/// Recheck using a nearby earlier projection.
///
/// Never return a window that excludes the
/// original Instant.
pub fn civil_calendar_window_at(
    instant: Instant,
    calendar: CalendarKind,
    period: CivilPeriodKind,
    timezone: &str,
) -> Result<CivilWindow, WindowError> {
    let candidate = |probe: Instant| {
        let projected =
            project_civil_nearest_nanosecond(
                probe,
                calendar,
                timezone,
            ).map_err(WindowError::CivilProjection)?;

        let window = civil_calendar_window(
            projected.clock.date,
            period,
            timezone,
        )?;

        if !window.contains(instant) {
            return Err(WindowError::AnchorOutsideMembership);
        }

        Ok(window)
    };

    let original_error = match candidate(instant) {
        Ok(window) => return Ok(window),
        Err(error) => error,
    };

    // One SI nanosecond, rounded upward into the
    // canonical duration domain.
    let probe_distance = Duration::from_whole_units(
        1,
        1,
        Rounding::Ceiling,
    ).expect("one nanosecond fits canonical duration");

    if let Some(earlier) = probe_distance.retreat(instant) {
        if let Ok(window) = candidate(earlier) {
            return Ok(window);
        }
    }

    Err(original_error)
}

use super::super::super::calendar::arithmetic::{
    calendar_week_period,
    calendar_month_period,
    calendar_year_period,
};
