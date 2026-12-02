#![cfg(feature = "human-calendar")]

use outflo::derivation::time::resolution::calendar::*;
use outflo::derivation::time::resolution::calendar::arithmetic::*;

fn date(
    year: i32,
    month: u8,
    day: u8,
) -> CalendarDate {
    CalendarDate {
        calendar: CalendarKind::Gregorian,
        extended_year: year,
        month_number: month,
        leap_month: false,
        day,
    }
}

fn amounts(difference: &CalendarDifference) -> Vec<i32> {
    difference.components().iter()
        .map(|component| component.amount)
        .collect()
}

#[test]
fn preserves_month_overflow_policy() {
    let start = date(2023, 1, 31);
    let end = date(2023, 2, 28);

    let constrained = calendar_difference(
        start,
        end,
        &[CalendarUnit::Month],
        CalendarOverflow::Constrain,
    ).unwrap();

    assert_eq!(amounts(&constrained), vec![1]);
    assert_eq!(constrained.remaining_days(), 0);
    assert_eq!(constrained.recover(start), Ok(end));

    let rejected = calendar_difference(
        start,
        end,
        &[CalendarUnit::Month],
        CalendarOverflow::Reject,
    ).unwrap();

    assert_eq!(amounts(&rejected), vec![0]);
    assert_eq!(rejected.remaining_days(), 28);
    assert_eq!(rejected.recover(start), Ok(end));
}

#[test]
fn preserves_directional_asymmetry() {
    let a = date(2023, 1, 31);
    let b = date(2023, 2, 28);

    let forward = calendar_difference(
        a,
        b,
        &[CalendarUnit::Month],
        CalendarOverflow::Constrain,
    ).unwrap();

    let backward = calendar_difference(
        b,
        a,
        &[CalendarUnit::Month],
        CalendarOverflow::Constrain,
    ).unwrap();

    assert_eq!(amounts(&forward), vec![1]);
    assert_eq!(forward.remaining_days(), 0);

    assert_eq!(amounts(&backward), vec![0]);
    assert_eq!(backward.remaining_days(), -28);

    assert_eq!(forward.recover(a), Ok(b));
    assert_eq!(backward.recover(b), Ok(a));
}

#[test]
fn preserves_leap_year_relationships() {
    let start = date(2020, 2, 29);
    let end = date(2021, 2, 28);

    let constrained = calendar_difference(
        start,
        end,
        &[CalendarUnit::Year],
        CalendarOverflow::Constrain,
    ).unwrap();

    assert_eq!(amounts(&constrained), vec![1]);
    assert_eq!(constrained.remaining_days(), 0);
    assert_eq!(constrained.recover(start), Ok(end));

    let rejected = calendar_difference(
        start,
        end,
        &[CalendarUnit::Year],
        CalendarOverflow::Reject,
    ).unwrap();

    assert_eq!(amounts(&rejected), vec![0]);
    assert_eq!(rejected.remaining_days(), 365);
    assert_eq!(rejected.recover(start), Ok(end));
}

#[test]
fn decomposes_multiple_calendar_units() {
    let start = date(2020, 1, 15);
    let end = date(2023, 4, 26);

    let difference = calendar_difference(
        start,
        end,
        CALENDAR_DIFFERENCE_UNITS,
        CalendarOverflow::Constrain,
    ).unwrap();

    assert_eq!(
        amounts(&difference),
        vec![3, 3, 1, 4]
    );

    assert_eq!(difference.remaining_days(), 0);
    assert_eq!(difference.recover(start), Ok(end));

    let reverse = calendar_difference(
        end,
        start,
        CALENDAR_DIFFERENCE_UNITS,
        CalendarOverflow::Constrain,
    ).unwrap();

    assert_eq!(reverse.recover(end), Ok(start));
}

#[test]
fn preserves_anchor_based_month_addition() {
    let start = date(2023, 1, 31);
    let end = date(2023, 3, 31);

    // January 31 + two months.
    // Not January 31 + one month + one month.
    for overflow in [
        CalendarOverflow::Reject,
        CalendarOverflow::Constrain,
    ] {
        let difference = calendar_difference(
            start,
            end,
            &[CalendarUnit::Month],
            overflow,
        ).unwrap();

        assert_eq!(amounts(&difference), vec![2]);
        assert_eq!(difference.remaining_days(), 0);
        assert_eq!(difference.recover(start), Ok(end));
    }
}

#[test]
fn accepts_selected_units_and_exact_day_residual() {
    let start = date(2024, 1, 1);
    let end = date(2024, 1, 18);

    let difference = calendar_difference(
        start,
        end,
        &[CalendarUnit::Week],
        CalendarOverflow::Reject,
    ).unwrap();

    assert_eq!(amounts(&difference), vec![2]);
    assert_eq!(difference.remaining_days(), 3);
    assert_eq!(difference.recover(start), Ok(end));

    let days = calendar_difference(
        start,
        end,
        &[],
        CalendarOverflow::Reject,
    ).unwrap();

    assert!(days.components().is_empty());
    assert_eq!(days.remaining_days(), 17);
    assert_eq!(days.recover(start), Ok(end));
}

#[test]
fn preserves_zero_and_rejects_invalid_unit_order() {
    let anchor = date(2024, 1, 1);

    let zero = calendar_difference(
        anchor,
        anchor,
        CALENDAR_DIFFERENCE_UNITS,
        CalendarOverflow::Reject,
    ).unwrap();

    assert_eq!(amounts(&zero), vec![0, 0, 0, 0]);
    assert_eq!(zero.remaining_days(), 0);
    assert_eq!(zero.recover(anchor), Ok(anchor));

    for units in [
        &[CalendarUnit::Day, CalendarUnit::Year][..],
        &[CalendarUnit::Month, CalendarUnit::Month],
    ] {
        assert_eq!(
            calendar_difference(
                anchor,
                anchor,
                units,
                CalendarOverflow::Reject,
            ),
            Err(CalendarDifferenceError::InvalidUnitOrder)
        );
    }

    let other = calendar_date_from_mjd(
        calendar_date_to_mjd(anchor).unwrap(),
        CalendarKind::Hebrew,
    ).unwrap();

    assert_eq!(
        calendar_difference(
            anchor,
            other,
            CALENDAR_DIFFERENCE_UNITS,
            CalendarOverflow::Reject,
        ),
        Err(CalendarDifferenceError::DifferentCalendars)
    );
}

#[test]
fn exercises_every_supported_calendar() {
    use outflo::diagnostics::process_resources;
    use std::time::Instant as MonotonicInstant;

    let base = calendar_date_to_mjd(
        date(2020, 1, 1)
    ).unwrap();

    let before = process_resources();
    let start = MonotonicInstant::now();

    let mut count = 0;

    for &calendar in SUPPORTED_CALENDARS {
        for offset in 0..64 {
            let a = calendar_date_from_mjd(
                base + offset * 13,
                calendar,
            ).unwrap();

            let b = calendar_date_from_mjd(
                base + 900 + offset * 7,
                calendar,
            ).unwrap();

            for (first, second) in [(a, b), (b, a)] {
                for overflow in [
                    CalendarOverflow::Reject,
                    CalendarOverflow::Constrain,
                ] {
                    let difference = calendar_difference(
                        first,
                        second,
                        CALENDAR_DIFFERENCE_UNITS,
                        overflow,
                    ).unwrap();

                    assert_eq!(
                        difference.recover(first),
                        Ok(second),
                        "{calendar:?} {overflow:?}"
                    );

                    count += 1;
                }
            }
        }
    }

    assert_eq!(count, 4_608);

    println!("Calendar difference recoveries: {count}");
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
}

#[test]
fn composes_real_calendar_relationship() {
    let start = date(2026, 7, 22);
    let end = date(2026, 12, 2);

    let difference = calendar_difference(
        start,
        end,
        CALENDAR_DIFFERENCE_UNITS,
        CalendarOverflow::Constrain,
    ).unwrap();

    assert_eq!(difference.recover(start), Ok(end));

    println!("Start: {start:?}");
    println!("Destination: {end:?}");
    println!("Calendar difference: {difference:?}");

    println!(
        "Calendar days: {}",
        calendar_day_difference(start, end).unwrap()
    );

    println!("Exact calendar recomposition: PASS");
}
