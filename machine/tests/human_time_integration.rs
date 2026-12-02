// OUTFLŌ — THE MACHINE
// Final integrated Human Time verification.
// Existing mathematical owners only.

use outflo::derivation::time::{
    Instant,
    quantity::Duration,
    interval::{Interval, CoordinateSpan, CoordinateSet},
    recurrence::*,
};

fn instant(value: i128) -> Instant {
    Instant::from_coordinate(value)
}

fn coordinates(items: &[CompoundOccurrence]) -> Vec<Instant> {
    items.iter().map(|item| item.instant).collect()
}

fn singleton(value: Instant) -> CoordinateSet {
    CoordinateSet::new(vec![
        CoordinateSpan::new(value, value).unwrap()
    ])
}

fn fixed(anchor: Instant, step: u128) -> FixedRecurrence {
    FixedRecurrence::new(
        anchor,
        Duration::from_outfloseconds(step),
        false,
    ).unwrap()
}

#[test]
fn integrates_abstract_recurrence_and_sets() {
    let first = fixed(Instant::ZERO, 10);
    let second = fixed(Instant::ZERO, 20);

    let window = CoordinateSet::from_intervals(&[
        Interval::new(instant(10), instant(51)).unwrap()
    ]);

    let exclusions = CoordinateSet::from_intervals(&[
        Interval::new(instant(20), instant(40)).unwrap()
    ]);

    let result = compose_recurrences(
        &[
            RecurrenceSlice::Fixed {
                rule: first,
                start: 1,
                end: 5,
            },
            RecurrenceSlice::Fixed {
                rule: second,
                start: 1,
                end: 2,
            },
        ],
        CompoundOperation::Union,
        7,
    ).unwrap();

    let filtered =
        apply_coordinate_exclusions(result, &exclusions);

    assert_eq!(
        coordinates(&filtered.selected),
        vec![instant(10), instant(40), instant(50)]
    );

    assert_eq!(
        coordinates(&filtered.excluded),
        vec![instant(20), instant(30)]
    );

    assert_eq!(filtered.evidence.len(), 7);
    assert_eq!(filtered.selected[1].evidence.len(), 2);

    let permitted = window.difference(&exclusions);

    let direct = enumerate_fixed_in_window(
        first, &permitted, 3
    ).unwrap();

    assert_eq!(
        coordinates(&direct.selected),
        coordinates(&filtered.selected)
    );

    assert_eq!(direct.evidence.len(), 3);

    for (entry, index) in direct.evidence.iter().zip([1, 4, 5]) {
        assert_eq!(entry.index, OccurrenceIndex::Fixed(index));
        assert_eq!(entry.branch, 0);
    }

    let terminal = enumerate_fixed_in_window(
        fixed(Instant::MIN, 1),
        &singleton(Instant::MAX),
        1,
    ).unwrap();

    assert_eq!(terminal.selected[0].instant, Instant::MAX);
    assert_eq!(
        terminal.evidence[0].index,
        OccurrenceIndex::Fixed(u128::MAX)
    );

    println!("Abstract recurrence and sets: VERIFIED");
}

#[cfg(feature = "human-civil")]
mod human {
    use super::*;

    use outflo::derivation::time::resolution::{
        calendar::{
            CalendarDate,
            CalendarKind,
            CalendarClockTime,
            SUPPORTED_CALENDARS,
            calendar_date_to_mjd,
            calendar_date_from_mjd,
            resolve_calendar_clock,
            arithmetic::CalendarUnit,
        },
        civil::project_civil_nearest_nanosecond,
    };

    const HOUR: u64 = 3_600_000_000_000;
    const MINUTE: u64 = 60_000_000_000;

    fn date(year: i32, month: u8, day: u8) -> CalendarDate {
        CalendarDate {
            calendar: CalendarKind::Gregorian,
            extended_year: year,
            month_number: month,
            leap_month: false,
            day,
        }
    }

    fn utc(date: CalendarDate, position: u64) -> Instant {
        resolve_calendar_clock(CalendarClockTime {
            date,
            clock_nanosecond_of_day: position,
        }).unwrap()
    }

    fn daily(
        anchor: CalendarDate,
        clock: u64,
        inserted: bool,
        zone: &str,
        gap: GapPolicy,
    ) -> CivilRecurrence {
        CivilRecurrence::new(
            CalendarRecurrence::new(
                anchor,
                CalendarUnit::Day,
                1,
                InvalidDatePolicy::Reject,
            ).unwrap(),
            clock,
            inserted,
            zone,
            gap,
            FoldPolicy::Both,
        ).unwrap()
    }

    #[test]
    fn integrates_weekdays_dst_discovery_and_exclusions() {
        let anchor = date(2024, 3, 4);

        let rule = daily(
            anchor, 9 * HOUR, false,
            "America/New_York", GapPolicy::Reject,
        ).with_weekdays(
            WeekdaySelector::new(&[1, 3, 5], None).unwrap()
        ).with_excluded_dates(
            CalendarDateExclusions::new(&[
                date(2024, 3, 11)
            ]).unwrap()
        );

        let window = CoordinateSet::from_intervals(&[
            Interval::new(
                utc(date(2024, 3, 4), 0),
                utc(date(2024, 3, 19), 0),
            ).unwrap()
        ]);

        let result = discover_civil_in_window(
            &rule, &window, 32
        ).unwrap();

        let expected = vec![
            utc(date(2024, 3, 4), 14 * HOUR),
            utc(date(2024, 3, 6), 14 * HOUR),
            utc(date(2024, 3, 8), 14 * HOUR),
            utc(date(2024, 3, 13), 13 * HOUR),
            utc(date(2024, 3, 15), 13 * HOUR),
            utc(date(2024, 3, 18), 13 * HOUR),
        ];

        assert_eq!(coordinates(&result.selected), expected);

        for item in &result.selected {
            let projected = project_civil_nearest_nanosecond(
                item.instant,
                CalendarKind::Gregorian,
                "America/New_York",
            ).unwrap();

            assert_eq!(
                projected.clock.nanosecond_of_day,
                9 * HOUR
            );

            assert!(!projected.clock.inserted_second);
        }

        assert!(result.evidence.iter().any(|entry| {
            entry.index == OccurrenceIndex::Civil(7)
                && entry.result == ResolvedOccurrence::Civil(
                    CivilOccurrence::SkippedExcludedDate(
                        date(2024, 3, 11)
                    )
                )
        }));

        let original = result.evidence.clone();

        let excluded = utc(date(2024, 3, 15), 13 * HOUR);

        let filtered = apply_coordinate_exclusions(
            result, &singleton(excluded)
        );

        assert_eq!(filtered.selected.len(), 5);
        assert_eq!(filtered.excluded.len(), 1);
        assert_eq!(filtered.excluded[0].instant, excluded);
        assert_eq!(filtered.evidence, original);
        assert_eq!(rule.calendar().anchor(), anchor);

        println!("Civil intent, DST and exclusions: VERIFIED");
    }

    #[test]
    fn integrates_fixed_and_civil_fold_membership() {
        let rule = daily(
            date(2024, 11, 3),
            HOUR + 30 * MINUTE,
            false,
            "America/New_York",
            GapPolicy::Reject,
        );

        let earlier = utc(
            date(2024, 11, 3), 5 * HOUR + 30 * MINUTE
        );

        let later = utc(
            date(2024, 11, 3), 6 * HOUR + 30 * MINUTE
        );

        let civil = rule.occurrence(0).unwrap();

        assert_eq!(civil.selected(), vec![earlier, later]);

        let fixed_rule = fixed(
            earlier,
            Duration::between(earlier, later).outfloseconds(),
        );

        let result = compose_recurrences(
            &[
                RecurrenceSlice::Fixed {
                    rule: fixed_rule,
                    start: 0,
                    end: 1,
                },
                RecurrenceSlice::Civil {
                    rule: rule.clone(),
                    start: 0,
                    end: 0,
                },
            ],
            CompoundOperation::Intersection,
            3,
        ).unwrap();

        assert_eq!(
            coordinates(&result.selected),
            vec![earlier, later]
        );

        assert_eq!(result.evidence.len(), 3);
        assert_eq!(result.selected[0].evidence, vec![0, 2]);
        assert_eq!(result.selected[1].evidence, vec![1, 2]);

        let window = CoordinateSet::from_intervals(&[
            Interval::new(earlier, later).unwrap()
        ]);

        let discovered = discover_civil_in_window(
            &rule, &window, 10
        ).unwrap();

        assert_eq!(
            coordinates(&discovered.selected),
            vec![earlier]
        );

        let filtered = apply_coordinate_exclusions(
            result, &singleton(earlier)
        );

        assert_eq!(coordinates(&filtered.selected), vec![later]);
        assert_eq!(coordinates(&filtered.excluded), vec![earlier]);

        assert_eq!(
            filtered.evidence[2].result,
            ResolvedOccurrence::Civil(civil)
        );

        println!("Fixed and civil fold composition: VERIFIED");
    }

    #[test]
    fn integrates_inserted_second_across_all_calendars() {
        let anchor = date(2016, 12, 31);
        let nominal = 86_399_123_456_789u64;
        let inserted = 86_400_123_456_789u64;

        let expected = utc(anchor, inserted);

        assert!(expected > utc(anchor, nominal));

        let window = singleton(expected);
        let mjd = calendar_date_to_mjd(anchor).unwrap();

        let mut verified = 0;

        for &calendar in SUPPORTED_CALENDARS {
            let representation =
                calendar_date_from_mjd(mjd, calendar).unwrap();

            let rule = daily(
                representation,
                nominal,
                true,
                "UTC",
                GapPolicy::Skip,
            );

            let result = discover_civil_in_window(
                &rule, &window, 10
            ).unwrap();

            assert_eq!(
                coordinates(&result.selected),
                vec![expected]
            );

            assert_eq!(result.selected[0].evidence.len(), 1);

            let link = result.selected[0].evidence[0];

            assert_eq!(
                result.evidence[link].index,
                OccurrenceIndex::Civil(0)
            );

            let projected = project_civil_nearest_nanosecond(
                expected, calendar, "UTC"
            ).unwrap();

            assert_eq!(projected.clock.date, representation);
            assert_eq!(projected.clock.nanosecond_of_day, nominal);
            assert!(projected.clock.inserted_second);

            assert!(
                rule.occurrence(1).unwrap().selected().is_empty()
            );

            verified += 1;
        }

        assert_eq!(verified, SUPPORTED_CALENDARS.len());

        println!("Inserted-second integrations: {verified}");
    }
}
