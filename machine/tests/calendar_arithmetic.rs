#![cfg(feature = "human-calendar")]

use outflo::derivation::time::resolution::calendar::*;
use outflo::derivation::time::resolution::calendar::arithmetic::*;

fn gregorian(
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

#[test]
fn handles_month_and_year_overflow_explicitly() {
    let january = gregorian(2024, 1, 31);

    assert!(add_calendar_units(
        january,
        CalendarUnit::Month,
        1,
        CalendarOverflow::Reject,
    ).is_err());

    assert_eq!(
        add_calendar_units(
            january,
            CalendarUnit::Month,
            1,
            CalendarOverflow::Constrain,
        ),
        Ok(gregorian(2024, 2, 29))
    );

    assert_eq!(
        add_calendar_units(
            gregorian(2024, 2, 29),
            CalendarUnit::Year,
            1,
            CalendarOverflow::Constrain,
        ),
        Ok(gregorian(2025, 2, 28))
    );

    assert!(add_calendar_units(
        gregorian(2024, 2, 29),
        CalendarUnit::Year,
        1,
        CalendarOverflow::Reject,
    ).is_err());
}

#[test]
fn preserves_signed_day_relationships() {
    let first = gregorian(2024, 2, 28);
    let second = gregorian(2024, 3, 1);

    assert_eq!(
        calendar_day_difference(first, second),
        Ok(2)
    );

    assert_eq!(
        calendar_day_difference(second, first),
        Ok(-2)
    );

    assert_eq!(
        add_calendar_units(
            second,
            CalendarUnit::Day,
            -2,
            CalendarOverflow::Reject,
        ),
        Ok(first)
    );

    let mjd = calendar_date_to_mjd(first).unwrap();

    let hebrew = calendar_date_from_mjd(
        mjd,
        CalendarKind::Hebrew,
    ).unwrap();

    assert_eq!(
        calendar_day_difference(first, hebrew),
        Ok(0)
    );
}

#[test]
fn resolves_week_month_and_year_boundaries() {
    let date = gregorian(2024, 2, 29);

    let month = calendar_month_period(date).unwrap();

    assert_eq!(month.days(), 29);

    assert_eq!(
        month.start_mjd,
        calendar_date_to_mjd(
            gregorian(2024, 2, 1)
        ).unwrap()
    );

    assert_eq!(
        month.end_mjd,
        calendar_date_to_mjd(
            gregorian(2024, 3, 1)
        ).unwrap()
    );

    assert_eq!(
        calendar_year_period(date).unwrap().days(),
        366
    );

    let monday =
        calendar_week_period(date, 1).unwrap();

    let sunday =
        calendar_week_period(date, 7).unwrap();

    assert_eq!(monday.days(), 7);
    assert_eq!(sunday.days(), 7);

    assert_eq!(
        monday.start_mjd - sunday.start_mjd,
        1
    );
}

#[test]
fn resolves_iso_week_year_boundaries() {
    let date = gregorian(2021, 1, 1);

    let week = IsoWeekDate {
        year: 2020,
        week: 53,
        weekday: 5,
    };

    assert_eq!(project_iso_week_date(date), Ok(week));

    let recovered = resolve_iso_week_date(week).unwrap();

    assert_eq!(
        calendar_day_difference(date, recovered),
        Ok(0)
    );

    assert!(resolve_iso_week_date(IsoWeekDate {
        year: 2021,
        week: 53,
        weekday: 1,
    }).is_err());
}

#[test]
fn exercises_relationships_across_all_calendars() {
    let mut count = 0;

    for mjd in 60_310..60_676 {
        for &calendar in SUPPORTED_CALENDARS {
            let date =
                calendar_date_from_mjd(mjd, calendar)
                    .unwrap();

            let next_day = add_calendar_units(
                date,
                CalendarUnit::Day,
                1,
                CalendarOverflow::Reject,
            ).unwrap();

            assert_eq!(
                calendar_date_to_mjd(next_day),
                Ok(mjd + 1)
            );

            let next_week = add_calendar_units(
                date,
                CalendarUnit::Week,
                1,
                CalendarOverflow::Reject,
            ).unwrap();

            assert_eq!(
                calendar_date_to_mjd(next_week),
                Ok(mjd + 7)
            );

            let month =
                calendar_month_period(date).unwrap();

            let year =
                calendar_year_period(date).unwrap();

            assert!(month.start_mjd <= mjd);
            assert!(mjd < month.end_mjd);

            assert!(year.start_mjd <= month.start_mjd);
            assert!(month.end_mjd <= year.end_mjd);

            let month_start = calendar_date_from_mjd(
                month.start_mjd,
                calendar,
            ).unwrap();

            let next_month = add_calendar_units(
                month_start,
                CalendarUnit::Month,
                1,
                CalendarOverflow::Constrain,
            ).unwrap();

            assert_eq!(
                calendar_date_to_mjd(next_month),
                Ok(month.end_mjd)
            );

            let year_start = calendar_date_from_mjd(
                year.start_mjd,
                calendar,
            ).unwrap();

            let next_year = add_calendar_units(
                year_start,
                CalendarUnit::Year,
                1,
                CalendarOverflow::Constrain,
            ).unwrap();

            assert_eq!(
                calendar_date_to_mjd(next_year),
                Ok(year.end_mjd)
            );

            count += 1;
        }
    }

    assert_eq!(count, 6_588);

    println!("Calendar relationship cases: {}", count);
}
