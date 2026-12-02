#![cfg(feature = "human-civil")]

use outflo::derivation::time::{
    Instant,

    quantity::{
        Duration,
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

fn elapsed_ns(window: &CivilWindow) -> u128 {
    window.duration()
        .to_nanoseconds()
        .rounded(Rounding::NearestTiesEven)
        .unwrap()
}

#[test]
fn preserves_variable_civil_day_lengths() {
    let cases = [
        (2024, 3, 10, "America/New_York", 82_800u128),
        (2024, 11, 3, "America/New_York", 90_000),
        (2024, 10, 6, "Australia/Lord_Howe", 84_600),
        (2018, 11, 4, "America/Sao_Paulo", 82_800),
        (2024, 1, 1, "UTC", 86_400),
    ];

    for (year, month, day, zone, seconds) in cases {
        let window = civil_day_window(
            date(year, month, day),
            zone,
        ).unwrap();

        assert_eq!(window.intervals().len(), 1);

        assert_eq!(
            elapsed_ns(&window),
            seconds * 1_000_000_000,
            "{year}-{month}-{day} {zone}"
        );

        let interval = window.intervals()[0];

        assert!(window.contains(interval.start()));
        assert!(!window.contains(interval.end()));

        println!("{zone} {year}-{month}-{day}: {seconds}s");
    }
}

#[test]
fn preserves_skipped_civil_dates() {
    let window = civil_day_window(
        date(2011, 12, 30),
        "Pacific/Apia",
    ).unwrap();

    assert!(window.is_empty());
    assert!(window.membership().is_empty());
    assert_eq!(window.duration(), Duration::ZERO);

    let previous = civil_day_window(
        date(2011, 12, 29),
        "Pacific/Apia",
    ).unwrap();

    let next = civil_day_window(
        date(2011, 12, 31),
        "Pacific/Apia",
    ).unwrap();

    assert_eq!(
        previous.intervals()[0].end(),
        next.intervals()[0].start()
    );

    println!("Skipped civil date: preserved as empty membership");
}

#[test]
fn preserves_disjoint_civil_date_membership() {
    let previous = civil_day_window(
        date(1988, 10, 29),
        "America/Goose_Bay",
    ).unwrap();

    let next = civil_day_window(
        date(1988, 10, 30),
        "America/Goose_Bay",
    ).unwrap();

    assert_eq!(previous.intervals().len(), 2);
    assert_eq!(next.intervals().len(), 2);

    assert_eq!(
        elapsed_ns(&previous),
        93_540_000_000_000
    );

    assert_eq!(
        elapsed_ns(&next),
        86_460_000_000_000
    );

    // Independently checked UTC transition fixtures.
    let first_midnight =
        resolve_unix_milliseconds(
            594_180_000_000
        ).unwrap();

    let rollback =
        resolve_unix_milliseconds(
            594_180_060_000
        ).unwrap();

    let second_midnight =
        resolve_unix_milliseconds(
            594_187_200_000
        ).unwrap();

    assert!(next.contains(first_midnight));
    assert!(!previous.contains(first_midnight));

    assert!(previous.contains(rollback));
    assert!(!next.contains(rollback));

    assert!(next.contains(second_midnight));
    assert!(!previous.contains(second_midnight));

    assert!(
        previous.membership()
            .is_disjoint(&next.membership())
    );

    let first = calendar_date_to_mjd(
        date(1988, 10, 29)
    ).unwrap();

    let combined = civil_period_window(
        CalendarKind::Gregorian,
        first,
        first + 2,
        "America/Goose_Bay",
    ).unwrap();

    assert_eq!(
        previous.membership().union(&next.membership()),
        combined.membership()
    );

    assert_eq!(
        previous.duration().checked_add(next.duration()),
        Some(combined.duration())
    );

    assert_eq!(combined.intervals().len(), 1);

    println!("Disjoint date membership: PASS");
    println!("Adjacent calendar period recomposition: PASS");
}

#[test]
fn preserves_utc_leap_and_historical_adjustments() {
    let leap = civil_day_window(
        date(2016, 12, 31),
        "UTC",
    ).unwrap();

    assert_eq!(
        elapsed_ns(&leap),
        86_401_000_000_000
    );

    let tokyo = civil_day_window(
        date(2017, 1, 1),
        "Asia/Tokyo",
    ).unwrap();

    assert_eq!(
        elapsed_ns(&tokyo),
        86_401_000_000_000
    );

    let historical = civil_day_window(
        date(1970, 1, 1),
        "UTC",
    ).unwrap();

    assert_eq!(
        elapsed_ns(&historical),
        86_400_002_592_000
    );
}

#[test]
fn composes_complete_local_calendar_periods() {
    let first = calendar_date_to_mjd(
        date(2024, 1, 1)
    ).unwrap();

    let end = calendar_date_to_mjd(
        date(2025, 1, 1)
    ).unwrap();

    let annual = civil_period_window(
        CalendarKind::Gregorian,
        first,
        end,
        "America/New_York",
    ).unwrap();

    let mut total = Duration::ZERO;

    let mut membership =
        outflo::derivation::time::interval::
            CoordinateSet::default();

    for mjd in first..end {
        let date = calendar_date_from_mjd(
            mjd,
            CalendarKind::Gregorian,
        ).unwrap();

        let day = civil_day_window(
            date,
            "America/New_York",
        ).unwrap();

        assert!(membership.is_disjoint(&day.membership()));

        membership = membership.union(&day.membership());

        total = total.checked_add(day.duration()).unwrap();
    }

    assert_eq!(membership, annual.membership());
    assert_eq!(total, annual.duration());

    println!("Civil date compositions: {}", end - first);
    println!("Annual membership recomposition: PASS");
}

#[test]
fn rejects_invalid_and_unconfirmed_windows() {
    assert!(
        civil_day_window(
            date(1900, 1, 1),
            "UTC",
        ).is_err()
    );

    assert!(
        civil_day_window(
            date(2030, 1, 1),
            "UTC",
        ).is_err()
    );

    assert_eq!(
        civil_day_window(
            date(2024, 1, 1),
            "Invalid/Timezone",
        ),
        Err(WindowError::UnknownTimezone)
    );

    assert_eq!(
        civil_period_window(
            CalendarKind::Gregorian,
            60_000,
            60_000,
            "UTC",
        ),
        Err(WindowError::InvalidPeriod)
    );
}

#[test]
fn exercises_all_timezones_and_calendars() {
    use std::time::{
        SystemTime,
        UNIX_EPOCH,
        Instant as MonotonicInstant,
    };

    use outflo::diagnostics::process_resources;

    let unix_now = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ).unwrap();

    let now = resolve_unix_milliseconds(unix_now).unwrap();

    let before = process_resources();
    let start = MonotonicInstant::now();

    let mut count = 0;

    for timezone in supported_timezones() {
        for &calendar in SUPPORTED_CALENDARS {
            let projected =
                project_civil_nearest_nanosecond(
                    now,
                    calendar,
                    timezone,
                ).unwrap();

            let window = civil_day_window(
                projected.clock.date,
                timezone,
            ).unwrap();

            assert!(
                window.contains(now),
                "{timezone} {calendar:?}"
            );

            assert!(!window.is_empty());

            assert!(
                !window.contains(Instant::MIN)
            );

            assert_eq!(
                window.membership().cardinality().to_u128(),
                Some(window.duration().outfloseconds())
            );

            count += 1;
        }
    }

    assert_eq!(count, 10_764);

    println!("Live civil calendar windows: {count}");
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
}
