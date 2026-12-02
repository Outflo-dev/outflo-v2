#![cfg(feature = "human-civil")]

use outflo::derivation::time::Instant;

use outflo::derivation::time::resolution::{
    calendar::*,
    civil::*,
    utc::{UtcClockTime, resolve_utc_clock},
    unix::resolve_unix_milliseconds,
};

const SECOND: u64 = 1_000_000_000;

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

fn clock(
    date: CalendarDate,
    hour: u64,
    minute: u64,
) -> CivilClockTime {
    CivilClockTime {
        date,
        nanosecond_of_day:
            (hour * 3600 + minute * 60) * SECOND,
        inserted_second: false,
    }
}

fn contains_instant(
    resolution: CivilResolution,
    instant: Instant,
) -> bool {
    match resolution {
        CivilResolution::Unique(value) => value == instant,

        CivilResolution::Ambiguous { earlier, later } => {
            earlier == instant || later == instant
        }

        CivilResolution::Nonexistent => false,
    }
}

#[test]
fn exercises_every_timezone_and_calendar() {
    assert_eq!(
        timezone_database_version(),
        Some("2026f")
    );

    // Actual observation from civil-time-P0KVzP.
    let instant =
        resolve_unix_milliseconds(
            1_796_184_770_919
        ).unwrap();

    assert_eq!(
        instant.coordinate(),
        849_690_765_290_098_273_153_385_873_192
    );

    let mut count = 0;

    for name in supported_timezones() {
        for &calendar in SUPPORTED_CALENDARS {
            let projected =
                project_civil_nearest_nanosecond(
                    instant,
                    calendar,
                    name,
                ).unwrap();

            let recovered =
                resolve_civil_clock(
                    projected.clock,
                    name,
                ).unwrap();

            assert!(
                contains_instant(recovered, instant),
                "{name} {calendar:?}"
            );

            count += 1;
        }
    }

    assert_eq!(count, 10_764);

    println!("Native civil-calendar recoveries: {}", count);
}

#[test]
fn preserves_dst_ambiguity_and_nonexistence() {
    let gap = clock(
        gregorian(2024, 3, 10),
        2,
        30,
    );

    assert_eq!(
        resolve_civil_clock(gap, "America/New_York"),
        Ok(CivilResolution::Nonexistent)
    );

    let fold = clock(
        gregorian(2024, 11, 3),
        1,
        30,
    );

    assert_eq!(
        resolve_civil_clock(fold, "America/New_York"),
        Ok(CivilResolution::Ambiguous {
            earlier: Instant::from_coordinate(
                824_072_409_282_841_442_215_588_846_560
            ),
            later: Instant::from_coordinate(
                824_073_815_747_735_949_561_425_459_092
            ),
        })
    );
}

#[test]
fn verifies_international_offsets() {
    let instant =
        resolve_unix_milliseconds(
            1_704_067_200_000
        ).unwrap();

    let cases = [
        ("America/New_York", -18_000),
        ("Europe/London", 0),
        ("Asia/Tokyo", 32_400),
        ("Asia/Kolkata", 19_800),
        ("Asia/Kathmandu", 20_700),
        ("Pacific/Kiritimati", 50_400),
    ];

    for (name, expected) in cases {
        let projected =
            project_civil_nearest_nanosecond(
                instant,
                CalendarKind::Gregorian,
                name,
            ).unwrap();

        assert_eq!(
            projected.offset_seconds,
            expected
        );
    }
}

#[test]
fn preserves_leap_seconds_in_every_timezone() {
    let instant = resolve_utc_clock(UtcClockTime {
        mjd: 57_753,
        clock_nanosecond_of_day: 86_400_123_456_789,
    }).unwrap();

    let mut count = 0;

    for name in supported_timezones() {
        let projected =
            project_civil_nearest_nanosecond(
                instant,
                CalendarKind::Gregorian,
                name,
            ).unwrap();

        assert!(projected.clock.inserted_second);

        assert!(
            contains_instant(
                resolve_civil_clock(
                    projected.clock,
                    name,
                ).unwrap(),
                instant,
            )
        );

        count += 1;
    }

    let tokyo =
        project_civil_nearest_nanosecond(
            instant,
            CalendarKind::Gregorian,
            "Asia/Tokyo",
        ).unwrap();

    assert_eq!(
        tokyo.clock.date,
        gregorian(2017, 1, 1)
    );

    assert_eq!(
        tokyo.clock.nanosecond_of_day,
        32_399_123_456_789
    );

    assert_eq!(count, 598);

    println!("International leap-second recoveries: {}", count);
}

#[test]
fn preserves_historical_clock_resolution() {
    let instant = resolve_utc_clock(UtcClockTime {
        mjd: 40_587,
        clock_nanosecond_of_day: 43_200_000_000_000,
    }).unwrap();

    for name in [
        "UTC",
        "America/New_York",
        "Europe/London",
        "Asia/Kolkata",
        "Asia/Tokyo",
    ] {
        for &calendar in SUPPORTED_CALENDARS {
            let projected =
                project_civil_nearest_nanosecond(
                    instant,
                    calendar,
                    name,
                ).unwrap();

            assert!(
                contains_instant(
                    resolve_civil_clock(
                        projected.clock,
                        name,
                    ).unwrap(),
                    instant,
                )
            );
        }
    }
}

#[test]
fn rejects_invalid_civil_representations() {
    let instant =
        resolve_unix_milliseconds(
            1_796_184_770_919
        ).unwrap();

    assert_eq!(
        project_civil_nearest_nanosecond(
            instant,
            CalendarKind::Gregorian,
            "Invalid/Timezone",
        ),
        Err(CivilError::UnknownTimezone)
    );

    let ordinary = clock(
        gregorian(2026, 12, 1),
        12,
        0,
    );

    assert_eq!(
        resolve_civil_clock(
            CivilClockTime {
                inserted_second: true,
                ..ordinary
            },
            "UTC",
        ),
        Ok(CivilResolution::Nonexistent)
    );

    assert!(
        project_civil_nearest_nanosecond(
            Instant::MIN,
            CalendarKind::Gregorian,
            "UTC",
        ).is_err()
    );
}
