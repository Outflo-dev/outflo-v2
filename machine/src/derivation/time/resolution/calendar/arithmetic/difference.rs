// OUTFLŌ — THE MACHINE
// Owner: Calendar-relative difference and recomposition.
//
// Calendar addition remains owned by add_calendar_units.
// Calendar differences are directional and policy-dependent.
// Calendar units are not fixed SI durations.

use super::{
    CalendarDate,
    CalendarError,
    CalendarUnit,
    CalendarOverflow,
    add_calendar_units,
    calendar_date_to_mjd,
    calendar_day_difference,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarDifferenceError {
    DifferentCalendars,
    InvalidUnitOrder,
    UnrepresentableDifference,
    Calendar(CalendarError),
}

impl From<CalendarError> for CalendarDifferenceError {
    fn from(error: CalendarError) -> Self {
        Self::Calendar(error)
    }
}

pub const CALENDAR_DIFFERENCE_UNITS: &[CalendarUnit] = &[
    CalendarUnit::Year,
    CalendarUnit::Month,
    CalendarUnit::Week,
    CalendarUnit::Day,
];

fn rank(unit: CalendarUnit) -> u8 {
    match unit {
        CalendarUnit::Year => 4,
        CalendarUnit::Month => 3,
        CalendarUnit::Week => 2,
        CalendarUnit::Day => 1,
    }
}

fn validate_units(
    units: &[CalendarUnit],
) -> Result<(), CalendarDifferenceError> {
    if units.windows(2).any(|pair| {
        rank(pair[0]) <= rank(pair[1])
    }) {
        return Err(
            CalendarDifferenceError::InvalidUnitOrder
        );
    }

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarComponent {
    pub unit: CalendarUnit,
    pub amount: i32,
}

/// Calendar-relative quantity.
///
/// Components apply sequentially in descending order.
/// The final residual is expressed in calendar days.
///
/// The destination is not stored in the difference.
/// Recovery must reconstruct it through arithmetic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarDifference {
    components: Vec<CalendarComponent>,
    remaining_days: i32,
    overflow: CalendarOverflow,
}

impl CalendarDifference {
    pub fn components(&self) -> &[CalendarComponent] {
        &self.components
    }

    pub const fn remaining_days(&self) -> i32 {
        self.remaining_days
    }

    pub const fn overflow(&self) -> CalendarOverflow {
        self.overflow
    }

    pub fn recover(
        &self,
        start: CalendarDate,
    ) -> Result<CalendarDate, CalendarDifferenceError> {
        apply_calendar_components(
            start,
            &self.components,
            self.remaining_days,
            self.overflow,
        )
    }
}

/// Apply external calendar components using one
/// explicit overflow policy and application order.
pub fn apply_calendar_components(
    start: CalendarDate,
    components: &[CalendarComponent],
    remaining_days: i32,
    overflow: CalendarOverflow,
) -> Result<CalendarDate, CalendarDifferenceError> {
    calendar_date_to_mjd(start)?;

    let units: Vec<_> = components.iter()
        .map(|component| component.unit)
        .collect();

    validate_units(&units)?;

    let mut current = start;

    for component in components {
        current = add_calendar_units(
            current,
            component.unit,
            component.amount,
            overflow,
        )?;
    }

    if remaining_days != 0 {
        current = add_calendar_units(
            current,
            CalendarUnit::Day,
            remaining_days,
            overflow,
        )?;
    }

    Ok(current)
}

/// Select the greatest usable magnitude without
/// passing the destination in the chosen direction.
///
/// Every candidate is added to the same component
/// anchor, not the previous candidate.
///
/// Invalid dates under Reject are skipped rather
/// than silently constrained.
fn take_component(
    start: CalendarDate,
    destination_mjd: i64,
    unit: CalendarUnit,
    overflow: CalendarOverflow,
) -> Result<(i32, CalendarDate), CalendarDifferenceError> {
    let start_mjd = calendar_date_to_mjd(start)?;

    let distance = destination_mjd - start_mjd;

    if distance == 0 {
        return Ok((0, start));
    }

    let direction = if distance < 0 {
        -1i32
    } else {
        1i32
    };

    // Days and weeks have fixed calendar-day counts.
    // They are still not fixed elapsed SI durations.
    let direct = match unit {
        CalendarUnit::Day => Some(distance),
        CalendarUnit::Week => Some(distance / 7),
        _ => None,
    };

    if let Some(amount) = direct {
        let amount = i32::try_from(amount)
            .map_err(|_| {
                CalendarDifferenceError::
                    UnrepresentableDifference
            })?;

        let result = add_calendar_units(
            start,
            unit,
            amount,
            overflow,
        )?;

        return Ok((amount, result));
    }

    // Use the existing calendar addition owner.
    // Every valid candidate is evaluated against
    // the destination's canonical calendar day.
    //
    // Bounds match the current arithmetic domain.
    let maximum = match unit {
        CalendarUnit::Year => 4_000,
        CalendarUnit::Month => 60_000,
        _ => unreachable!(),
    };

    let mut selected = (0, start);

    for magnitude in 1..=maximum {
        let amount = magnitude * direction;

        let candidate = match add_calendar_units(
            start,
            unit,
            amount,
            overflow,
        ) {
            Ok(candidate) => candidate,

            Err(CalendarError::InvalidDate)
                if overflow == CalendarOverflow::Reject =>
            {
                continue;
            }

            Err(CalendarError::OutsideCalendarRange) => {
                break;
            }

            Err(error) => return Err(error.into()),
        };

        let candidate_mjd =
            calendar_date_to_mjd(candidate)?;

        let passed = if direction > 0 {
            candidate_mjd > destination_mjd
        } else {
            candidate_mjd < destination_mjd
        };

        if passed {
            break;
        }

        selected = (amount, candidate);

        if candidate_mjd == destination_mjd {
            break;
        }
    }

    Ok(selected)
}

/// Derive a directional calendar difference.
///
/// Both dates must use the same calendar.
/// Selected units must be strictly descending.
/// Any remaining relationship is retained in days.
///
/// The difference from A to B is not assumed to be
/// the arithmetic negation of the difference B to A.
pub fn calendar_difference(
    start: CalendarDate,
    destination: CalendarDate,
    units: &[CalendarUnit],
    overflow: CalendarOverflow,
) -> Result<CalendarDifference, CalendarDifferenceError> {
    if start.calendar != destination.calendar {
        return Err(
            CalendarDifferenceError::DifferentCalendars
        );
    }

    validate_units(units)?;

    calendar_date_to_mjd(start)?;

    let destination_mjd =
        calendar_date_to_mjd(destination)?;

    let mut current = start;

    let mut components = Vec::with_capacity(units.len());

    for &unit in units {
        let (amount, next) = take_component(
            current,
            destination_mjd,
            unit,
            overflow,
        )?;

        components.push(CalendarComponent {
            unit,
            amount,
        });

        current = next;
    }

    let remaining_days = i32::try_from(
        calendar_day_difference(current, destination)?
    ).map_err(|_| {
        CalendarDifferenceError::UnrepresentableDifference
    })?;

    let result = CalendarDifference {
        components,
        remaining_days,
        overflow,
    };

    // Establish the inverse relationship before
    // returning a decomposition.
    if calendar_date_to_mjd(result.recover(start)?)?
        != destination_mjd
    {
        return Err(
            CalendarDifferenceError::
                UnrepresentableDifference
        );
    }

    Ok(result)
}
