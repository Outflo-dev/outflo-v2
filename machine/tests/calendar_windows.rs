#![cfg(feature = "human-civil")]

use outflo::derivation::time::{
    Instant,

    interval::Interval,

    quantity::{
        Duration,
        FixedUnit,
        Rounding,
    },

    resolution::{
        calendar::*,
        civil::*,
        unix::resolve_unix_milliseconds,
    },
};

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

fn elapsed_seconds(window: &CivilWindow) -> u128 {
    window.duration()
        .project_unit(FixedUnit::Second.nanoseconds())
        .unwrap()
        .recover(Rounding::Exact)
        .unwrap()
        .to_nanoseconds()
        .rounded(Rounding::NearestTiesEven)
        .unwrap()
        / 1_000_000_000
}

#[test]
fn resolves_variable_length_calendar_weeks() {
    let cases = [
        (date(2024, 3, 10), 1, 167u128),
        (date(2024, 11, 3), 1, 169),
        (date(2024, 3, 10), 7, 167),
        (date(2024, 11, 3), 7, 169),
    ];

    for (day, weekday, hours) in cases {
        let window = civil_calendar_window(
            day,
            CivilPeriodKind::Week {
                first_weekday_iso: weekday,
            },
            "America/New_York",
        ).unwrap();

        let (start, end) = window.local_period();

        assert_eq!(end - start, 7);
        assert_eq!(elapsed_seconds(&window), hours * 3600);
    }

    let day = date(2024, 3, 10);

    let monday = civil_calendar_window(
        day,
        CivilPeriodKind::Week {
            first_weekday_iso: 1,
        },
        "America/New_York",
    ).unwrap();

    let sunday = civil_calendar_window(
        day,
        CivilPeriodKind::Week {
            first_weekday_iso: 7,
        },
        "America/New_York",
    ).unwrap();

    assert_eq!(
        monday.local_period().0,
        calendar_date_to_mjd(date(2024, 3, 4)).unwrap()
    );

    assert_eq!(
        sunday.local_period().0,
        calendar_date_to_mjd(day).unwrap()
    );
}

#[test]
fn resolves_month_and_year_relationships() {
    let cases = [
        (
            date(2024, 2, 15),
            CivilPeriodKind::Month,
            "UTC",
            29u128 * 86_400,
        ),
        (
            date(2024, 3, 15),
            CivilPeriodKind::Month,
            "America/New_York",
            743 * 3600,
        ),
        (
            date(2024, 11, 15),
            CivilPeriodKind::Month,
            "America/New_York",
            721 * 3600,
        ),
        (
            date(2024, 6, 15),
            CivilPeriodKind::Year,
            "America/New_York",
            366 * 86_400,
        ),
        (
            date(2016, 6, 15),
            CivilPeriodKind::Year,
            "UTC",
            366 * 86_400 + 1,
        ),
    ];

    for (day, kind, timezone, seconds) in cases {
        let window = civil_calendar_window(
            day,
            kind,
            timezone,
        ).unwrap();

        assert_eq!(
            elapsed_seconds(&window),
            seconds,
            "{day:?} {kind:?} {timezone}"
        );
    }
}

#[test]
fn distinguishes_fixed_duration_from_civil_period() {
    let spring = civil_calendar_window(
        date(2024, 3, 10),
        CivilPeriodKind::Day,
        "America/New_York",
    ).unwrap();

    let fixed = Duration::from_whole_units(
        24,
        FixedUnit::Hour.nanoseconds(),
        Rounding::NearestTiesEven,
    ).unwrap();

    let start = spring.intervals()[0].start();

    let rolling = Interval::from_start(
        start,
        fixed,
    ).unwrap();

    assert_eq!(rolling.duration(), fixed);
    assert!(rolling.duration() > spring.duration());

    let trailing = Interval::until(
        rolling.end(),
        fixed,
    ).unwrap();

    assert_eq!(trailing, rolling);

    let difference = rolling.duration()
        .checked_sub(spring.duration())
        .unwrap();

    assert_eq!(
        difference.to_nanoseconds()
            .rounded(Rounding::NearestTiesEven)
            .unwrap(),
        3_600_000_000_000
    );

    println!("Fixed 24 hours and civil day remain distinct.");
}

#[test]
fn preserves_original_coordinate_at_midnight() {
    let day = date(2024, 1, 2);

    let expected = civil_day_window(
        day,
        "UTC",
    ).unwrap();

    let midnight = expected.intervals()[0].start();

    let just_before = midnight.retreat(1).unwrap();
    let just_after = midnight.advance(1).unwrap();

    // Both coordinates may have the same rounded
    // human representation while occupying different
    // canonical calendar windows.

    let before = civil_calendar_window_at(
        just_before,
        CalendarKind::Gregorian,
        CivilPeriodKind::Day,
        "UTC",
    ).unwrap();

    assert_eq!(
        before,
        civil_day_window(date(2024, 1, 1), "UTC")
            .unwrap()
    );

    assert!(before.contains(just_before));
    assert!(!before.contains(midnight));

    for instant in [midnight, just_after] {
        let current = civil_calendar_window_at(
            instant,
            CalendarKind::Gregorian,
            CivilPeriodKind::Day,
            "UTC",
        ).unwrap();

        assert_eq!(current, expected);
        assert!(current.contains(instant));
    }
}

#[test]
fn rejects_invalid_and_uncovered_periods() {
    for weekday in [0, 8] {
        assert!(
            civil_calendar_window(
                date(2024, 1, 1),
                CivilPeriodKind::Week {
                    first_weekday_iso: weekday,
                },
                "UTC",
            ).is_err()
        );
    }

    assert!(
        civil_calendar_window(
            date(2030, 1, 1),
            CivilPeriodKind::Year,
            "UTC",
        ).is_err()
    );

    assert!(
        civil_calendar_window_at(
            Instant::MIN,
            CalendarKind::Gregorian,
            CivilPeriodKind::Day,
            "UTC",
        ).is_err()
    );
}

#[test]
fn composes_calendar_month_from_its_days() {
    use outflo::derivation::time::interval::CoordinateSet;

    // A month containing an entirely skipped date.
    let month = civil_calendar_window(
        date(2011, 12, 15),
        CivilPeriodKind::Month,
        "Pacific/Apia",
    ).unwrap();

    let (start, end) = month.local_period();

    let mut membership = CoordinateSet::default();
    let mut total = Duration::ZERO;

    for mjd in start..end {
        let day = calendar_date_from_mjd(
            mjd,
            CalendarKind::Gregorian,
        ).unwrap();

        let window = civil_day_window(
            day,
            "Pacific/Apia",
        ).unwrap();

        assert!(membership.is_disjoint(&window.membership()));

        membership = membership.union(&window.membership());

        total = total.checked_add(window.duration()).unwrap();
    }

    assert_eq!(membership, month.membership());
    assert_eq!(total, month.duration());

    assert_eq!(
        elapsed_seconds(&month),
        30 * 86_400
    );

    println!("Skipped-date month recomposition: PASS");
}

#[test]
fn exercises_every_calendar_period_configuration() {
    use outflo::diagnostics::process_resources;
    use std::time::Instant as MonotonicInstant;

    // Fixed reference inside confirmed coverage.
    // Full calendar years remain verifiable here.
    let anchor =
        resolve_unix_milliseconds(
            1_704_067_200_000
        ).unwrap();

    let periods = [
        CivilPeriodKind::Day,

        CivilPeriodKind::Week {
            first_weekday_iso: 1,
        },

        CivilPeriodKind::Week {
            first_weekday_iso: 7,
        },

        CivilPeriodKind::Month,
        CivilPeriodKind::Year,
    ];

    let before = process_resources();
    let start = MonotonicInstant::now();

    let mut count = 0;

    for timezone in supported_timezones() {
        for &calendar in SUPPORTED_CALENDARS {
            for period in periods {
                let window = civil_calendar_window_at(
                    anchor,
                    calendar,
                    period,
                    timezone,
                ).unwrap();

                assert!(
                    window.contains(anchor),
                    "{timezone} {calendar:?} {period:?}"
                );

                assert!(!window.is_empty());

                assert_eq!(
                    window.membership()
                        .cardinality()
                        .to_u128(),
                    Some(window.duration().outfloseconds())
                );

                count += 1;
            }
        }
    }

    assert_eq!(count, 53_820);

    println!("Calendar Window configurations: {count}");
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
}

#[test]
fn resolves_live_calendar_and_rolling_windows() {
    use std::time::{SystemTime, UNIX_EPOCH};

    let unix_now = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ).unwrap();

    let now = resolve_unix_milliseconds(unix_now).unwrap();

    for period in [
        CivilPeriodKind::Day,
        CivilPeriodKind::Week {
            first_weekday_iso: 1,
        },
        CivilPeriodKind::Month,
    ] {
        let window = civil_calendar_window_at(
            now,
            CalendarKind::Gregorian,
            period,
            "America/New_York",
        ).unwrap();

        assert!(window.contains(now));

        println!("{period:?}: {:?}", window.intervals());
        println!("Duration: {:?}", window.duration());
    }

    let duration = Duration::from_whole_units(
        24,
        FixedUnit::Hour.nanoseconds(),
        Rounding::NearestTiesEven,
    ).unwrap();

    let trailing = Interval::until(now, duration).unwrap();

    assert_eq!(trailing.end(), now);
    assert_eq!(trailing.duration(), duration);

    println!("Rolling 24-hour Window: {trailing:?}");
    println!("Live calendar and rolling composition: PASS");
}
