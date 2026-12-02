#![cfg(feature = "human-calendar")]

use outflo::derivation::time::Instant;
use outflo::derivation::time::resolution::calendar::*;

use outflo::derivation::time::resolution::utc::{
    UtcClockTime,
    resolve_utc_clock,
};

use outflo::derivation::time::resolution::unix::{
    resolve_unix_milliseconds,
};

#[test]
fn resolves_independent_calendar_references() {
    let gregorian =
        calendar_date_from_mjd(
            40_587, CalendarKind::Gregorian
        ).unwrap();

    assert_eq!(gregorian.extended_year, 1970);
    assert_eq!(gregorian.month_number, 1);
    assert_eq!(gregorian.day, 1);

    let julian =
        calendar_date_from_mjd(
            40_587, CalendarKind::Julian
        ).unwrap();

    assert_eq!(julian.extended_year, 1969);
    assert_eq!(julian.month_number, 12);
    assert_eq!(julian.day, 19);

    let buddhist =
        calendar_date_from_mjd(
            40_587, CalendarKind::Buddhist
        ).unwrap();

    assert_eq!(buddhist.extended_year, 2513);
    assert_eq!(calendar_date_to_mjd(buddhist), Ok(40_587));

    assert_eq!(
        calendar_details(gregorian).unwrap().weekday_iso,
        4
    );
}

#[test]
fn preserves_all_calendar_dates_across_leap_year() {
    let mut count = 0;
    let mut hebrew_leap_month_found = false;

    for mjd in 60_310..60_676 {
        for &calendar in SUPPORTED_CALENDARS {
            let date =
                calendar_date_from_mjd(mjd, calendar)
                    .unwrap();

            assert_eq!(
                calendar_date_to_mjd(date),
                Ok(mjd)
            );

            if calendar == CalendarKind::Hebrew
                && date.leap_month
            {
                hebrew_leap_month_found = true;
            }

            count += 1;
        }
    }

    assert!(hebrew_leap_month_found);
    assert_eq!(count, 6_588);

    println!("Calendar date recoveries: {}", count);
}

#[test]
fn composes_actual_observation_across_all_calendars() {
    // Actual observation from calendar-qCVUqV Workbench.
    let unix_ms = 1_796_182_420_443;

    let instant =
        resolve_unix_milliseconds(unix_ms).unwrap();

    assert_eq!(
        instant.coordinate(),
        849_689_846_995_104_000_362_215_690_504
    );

    for &calendar in SUPPORTED_CALENDARS {
        let projected =
            project_calendar_clock_nearest_nanosecond(
                instant,
                calendar,
            ).unwrap();

        let recovered =
            resolve_calendar_clock(projected).unwrap();

        assert_eq!(recovered, instant);

        println!(
            "{:?} -> {:?} -> {}",
            calendar,
            calendar_details(projected.date).unwrap(),
            recovered.coordinate()
        );
    }

    assert_eq!(SUPPORTED_CALENDARS.len(), 18);
}

#[test]
fn preserves_leap_second_across_all_calendars() {
    let instant = resolve_utc_clock(UtcClockTime {
        mjd: 57_753,
        clock_nanosecond_of_day: 86_400_123_456_789,
    }).unwrap();

    for &calendar in SUPPORTED_CALENDARS {
        let clock =
            project_calendar_clock_nearest_nanosecond(
                instant,
                calendar,
            ).unwrap();

        assert_eq!(
            clock.clock_nanosecond_of_day,
            86_400_123_456_789
        );

        assert_eq!(
            resolve_calendar_clock(clock),
            Ok(instant)
        );
    }
}

#[test]
fn validates_eras_dates_and_supported_boundaries() {
    let reiwa = calendar_date_from_era(
        CalendarKind::Japanese,
        "reiwa",
        1,
        5,
        false,
        1,
    ).unwrap();

    assert_eq!(calendar_date_to_mjd(reiwa), Ok(58_604));

    assert!(calendar_date_from_era(
        CalendarKind::Japanese,
        "reiwa",
        1,
        4,
        false,
        30,
    ).is_err());

    let invalid = CalendarDate {
        calendar: CalendarKind::Gregorian,
        extended_year: 1900,
        month_number: 2,
        leap_month: false,
        day: 29,
    };

    assert!(calendar_date_to_mjd(invalid).is_err());

    assert!(calendar_date_to_mjd(CalendarDate {
        extended_year: 2000,
        ..invalid
    }).is_ok());

    assert!(calendar_date_from_mjd(
        i64::MAX, CalendarKind::Gregorian
    ).is_err());

    assert!(project_calendar_clock_nearest_nanosecond(
        Instant::MIN,
        CalendarKind::Gregorian,
    ).is_err());
}
