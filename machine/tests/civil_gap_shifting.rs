#![cfg(feature = "human-civil")]

use outflo::derivation::time::{
    recurrence::*,
    resolution::{
        calendar::{
            CalendarDate,
            CalendarKind,
            arithmetic::CalendarUnit,
        },
        civil::{
            CivilClockTime,
            resolve_civil_gap,
            project_civil_nearest_nanosecond,
        },
    },
};

const SECOND: u64 = 1_000_000_000;
const MINUTE: u64 = 60 * SECOND;
const HOUR: u64 = 60 * MINUTE;

fn date(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate {
        calendar: CalendarKind::Gregorian,
        extended_year: year,
        month_number: month,
        leap_month: false,
        day,
    }
}

fn clock(date: CalendarDate, ns: u64) -> CivilClockTime {
    CivilClockTime {
        date,
        nanosecond_of_day: ns,
        inserted_second: false,
    }
}

fn daily(anchor: CalendarDate) -> CalendarRecurrence {
    CalendarRecurrence::new(
        anchor,
        CalendarUnit::Day,
        1,
        InvalidDatePolicy::Reject,
    ).unwrap()
}

fn assert_gap(
    zone: &str,
    requested: CivilClockTime,
    backward: CivilClockTime,
    forward: CivilClockTime,
    seconds: u32,
) {
    let gap = resolve_civil_gap(requested, zone)
        .unwrap()
        .expect("Expected civil gap");

    assert_eq!(gap.nominal_seconds, seconds);
    assert!(gap.backward < gap.forward);

    for (instant, expected) in [
        (gap.backward, backward),
        (gap.forward, forward),
    ] {
        let projected = project_civil_nearest_nanosecond(
            instant,
            CalendarKind::Gregorian,
            zone,
        ).unwrap();

        assert_eq!(projected.clock.date, expected.date);
        assert_eq!(
            projected.clock.nanosecond_of_day,
            expected.nanosecond_of_day
        );
        assert!(!projected.clock.inserted_second);
    }
}

#[test]
fn resolves_one_hour_gap_with_fractional_precision() {
    let day = date(2024, 3, 10);
    let fraction = 123_456_789;

    assert_gap(
        "America/New_York",
        clock(day, 2 * HOUR + 30 * MINUTE + fraction),
        clock(day, HOUR + 30 * MINUTE + fraction),
        clock(day, 3 * HOUR + 30 * MINUTE + fraction),
        3600,
    );
}

#[test]
fn resolves_thirty_minute_gap() {
    let day = date(2024, 10, 6);

    assert_gap(
        "Australia/Lord_Howe",
        clock(day, 2 * HOUR + 15 * MINUTE),
        clock(day, HOUR + 45 * MINUTE),
        clock(day, 2 * HOUR + 45 * MINUTE),
        1800,
    );
}

#[test]
fn resolves_entire_skipped_civil_date() {
    assert_gap(
        "Pacific/Apia",
        clock(date(2011, 12, 30), 12 * HOUR),
        clock(date(2011, 12, 29), 12 * HOUR),
        clock(date(2011, 12, 31), 12 * HOUR),
        86_400,
    );
}

#[test]
fn preserves_original_recurrence_anchor() {
    let anchor = date(2024, 3, 9);
    let intended = 2 * HOUR + 30 * MINUTE;
    let zone = "America/New_York";

    for policy in [
        GapPolicy::ShiftForward,
        GapPolicy::ShiftBackward,
    ] {
        let rule = CivilRecurrence::new(
            daily(anchor),
            intended,
            false,
            zone,
            policy,
            FoldPolicy::Both,
        ).unwrap();

        let occurrence = rule.occurrence(1).unwrap();

        match (policy, occurrence) {
            (
                GapPolicy::ShiftForward,
                CivilOccurrence::ShiftedForward(gap),
            ) => assert_eq!(
                occurrence.selected(),
                vec![gap.forward]
            ),

            (
                GapPolicy::ShiftBackward,
                CivilOccurrence::ShiftedBackward(gap),
            ) => assert_eq!(
                occurrence.selected(),
                vec![gap.backward]
            ),

            _ => panic!("Incorrect displacement"),
        }

        assert_eq!(rule.calendar().anchor(), anchor);
        assert_eq!(rule.clock(), (intended, false));

        let CivilOccurrence::Unique(next) =
            rule.occurrence(2).unwrap()
        else {
            panic!("Unexpected subsequent occurrence");
        };

        let projected = project_civil_nearest_nanosecond(
            next,
            CalendarKind::Gregorian,
            zone,
        ).unwrap();

        assert_eq!(projected.clock.date, date(2024, 3, 11));
        assert_eq!(
            projected.clock.nanosecond_of_day,
            intended
        );
    }
}

#[test]
fn refuses_to_shift_unique_readings_and_folds() {
    for requested in [
        clock(date(2024, 3, 9), 2 * HOUR),
        clock(date(2024, 11, 3), HOUR + 30 * MINUTE),
    ] {
        assert_eq!(
            resolve_civil_gap(
                requested,
                "America/New_York",
            ).unwrap(),
            None
        );
    }
}

#[test]
fn refuses_to_manufacture_inserted_seconds() {
    for policy in [
        GapPolicy::ShiftForward,
        GapPolicy::ShiftBackward,
    ] {
        let rule = CivilRecurrence::new(
            daily(date(2016, 12, 31)),
            86_399 * SECOND,
            true,
            "UTC",
            policy,
            FoldPolicy::Both,
        ).unwrap();

        assert_eq!(
            rule.occurrence(1),
            Err(CivilRecurrenceError::NonexistentClock)
        );
    }
}

#[test]
fn refuses_displacement_outside_atomic_reference() {
    assert!(
        resolve_civil_gap(
            clock(
                date(1918, 3, 31),
                2 * HOUR + 30 * MINUTE,
            ),
            "America/New_York",
        ).is_err()
    );
}
