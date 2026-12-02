use outflo::derivation::time::{
    Instant,
    quantity::Duration,
    recurrence::*,
};

#[test]
fn resolves_full_domain_fixed_recurrence() {
    let unit = Duration::from_outfloseconds(1);

    let forward = FixedRecurrence::new(
        Instant::MIN,
        unit,
        false,
    ).unwrap();

    assert_eq!(
        forward.occurrence(u128::MAX),
        Ok(Instant::MAX)
    );

    assert_eq!(
        forward.index_of(Instant::MAX),
        Some(u128::MAX)
    );

    let backward = FixedRecurrence::new(
        Instant::MAX,
        unit,
        true,
    ).unwrap();

    assert_eq!(
        backward.occurrence(u128::MAX),
        Ok(Instant::MIN)
    );

    assert_eq!(
        backward.index_of(Instant::MIN),
        Some(u128::MAX)
    );
}

#[test]
fn rejects_invalid_and_nonmember_fixed_occurrences() {
    assert_eq!(
        FixedRecurrence::new(
            Instant::ZERO,
            Duration::ZERO,
            false,
        ),
        Err(RecurrenceError::ZeroStep)
    );

    let rule = FixedRecurrence::new(
        Instant::ZERO,
        Duration::from_outfloseconds(10),
        false,
    ).unwrap();

    assert_eq!(rule.occurrence(0), Ok(Instant::ZERO));
    assert_eq!(rule.index_of(Instant::ZERO), Some(0));

    assert_eq!(
        rule.index_of(Instant::from_coordinate(11)),
        None
    );

    assert_eq!(
        rule.index_of(Instant::from_coordinate(-10)),
        None
    );

    assert_eq!(
        rule.occurrence(u128::MAX),
        Err(RecurrenceError::OutsideDomain)
    );
}

#[test]
fn exercises_indexed_fixed_recurrence() {
    use outflo::diagnostics::process_resources;
    use std::time::Instant as MonotonicInstant;

    let rule = FixedRecurrence::new(
        Instant::MIN,
        Duration::from_outfloseconds(1_000_003),
        false,
    ).unwrap();

    let before = process_resources();
    let start = MonotonicInstant::now();

    for index in 0..10_000u128 {
        let occurrence = rule.occurrence(index).unwrap();

        assert_eq!(
            rule.index_of(occurrence),
            Some(index)
        );

        assert_eq!(
            Instant::MIN.distance(occurrence),
            index * 1_000_003
        );
    }

    println!("Fixed recurrence recoveries: 10000");
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
}

#[cfg(feature = "human-calendar")]
mod calendar {
    use super::*;

    use outflo::derivation::time::resolution::calendar::{
        *,
        arithmetic::*,
    };

    fn date(year: i32, month: u8, day: u8) -> CalendarDate {
        CalendarDate {
            calendar: CalendarKind::Gregorian,
            extended_year: year,
            month_number: month,
            leap_month: false,
            day,
        }
    }

    #[test]
    fn preserves_monthly_anchor_without_drift() {
        let rule = CalendarRecurrence::new(
            date(2023, 1, 31),
            CalendarUnit::Month,
            1,
            InvalidDatePolicy::Constrain,
        ).unwrap();

        let expected = [
            date(2023, 1, 31),
            date(2023, 2, 28),
            date(2023, 3, 31),
            date(2023, 4, 30),
            date(2023, 5, 31),
        ];

        for (index, expected) in expected.into_iter().enumerate() {
            assert_eq!(
                rule.occurrence(index as i64),
                Ok(Some(expected))
            );
        }
    }

    #[test]
    fn distinguishes_skipped_and_rejected_dates() {
        let skip = CalendarRecurrence::new(
            date(2023, 1, 31),
            CalendarUnit::Month,
            1,
            InvalidDatePolicy::Skip,
        ).unwrap();

        assert_eq!(skip.occurrence(1), Ok(None));

        assert_eq!(
            skip.occurrence(2),
            Ok(Some(date(2023, 3, 31)))
        );

        let reject = CalendarRecurrence::new(
            skip.anchor(),
            skip.unit(),
            skip.step(),
            InvalidDatePolicy::Reject,
        ).unwrap();

        assert_eq!(
            reject.occurrence(1),
            Err(CalendarRecurrenceError::Calendar(
                CalendarError::InvalidDate
            ))
        );
    }

    #[test]
    fn preserves_signed_indexes_and_leap_year_anchors() {
        let rule = CalendarRecurrence::new(
            date(2020, 2, 29),
            CalendarUnit::Year,
            1,
            InvalidDatePolicy::Constrain,
        ).unwrap();

        assert_eq!(
            rule.occurrence(-4),
            Ok(Some(date(2016, 2, 29)))
        );

        assert_eq!(
            rule.occurrence(1),
            Ok(Some(date(2021, 2, 28)))
        );

        assert_eq!(
            rule.occurrence(4),
            Ok(Some(date(2024, 2, 29)))
        );

        assert_eq!(
            rule.occurrence(i64::MAX),
            Err(CalendarRecurrenceError::OutsideIndexRange)
        );

        assert_eq!(
            CalendarRecurrence::new(
                date(2020, 2, 29),
                CalendarUnit::Year,
                0,
                InvalidDatePolicy::Constrain,
            ),
            Err(CalendarRecurrenceError::ZeroStep)
        );
    }

    #[test]
    fn exercises_all_supported_calendar_recurrences() {
        let base = calendar_date_to_mjd(
            date(2024, 1, 15)
        ).unwrap();

        let mut count = 0;

        for &calendar in SUPPORTED_CALENDARS {
            let anchor = calendar_date_from_mjd(
                base,
                calendar,
            ).unwrap();

            for unit in [
                CalendarUnit::Day,
                CalendarUnit::Week,
                CalendarUnit::Month,
                CalendarUnit::Year,
            ] {
                let rule = CalendarRecurrence::new(
                    anchor,
                    unit,
                    1,
                    InvalidDatePolicy::Constrain,
                ).unwrap();

                for index in -6i64..6 {
                    let expected = add_calendar_units(
                        anchor,
                        unit,
                        index as i32,
                        CalendarOverflow::Constrain,
                    ).unwrap();

                    assert_eq!(
                        rule.occurrence(index),
                        Ok(Some(expected))
                    );

                    count += 1;
                }
            }
        }

        assert_eq!(count, 864);

        println!("International calendar occurrences: {count}");
    }
}

#[cfg(feature = "human-civil")]
mod civil {
    use super::*;

    use outflo::derivation::time::{
        quantity::Rounding,

        resolution::{
            calendar::{
                CalendarDate,
                CalendarKind,
                arithmetic::CalendarUnit,
            },

            civil::project_civil_nearest_nanosecond,
        },
    };

    fn daily(
        year: i32,
        month: u8,
        day: u8,
    ) -> CalendarRecurrence {
        CalendarRecurrence::new(
            CalendarDate {
                calendar: CalendarKind::Gregorian,
                extended_year: year,
                month_number: month,
                leap_month: false,
                day,
            },
            CalendarUnit::Day,
            1,
            InvalidDatePolicy::Reject,
        ).unwrap()
    }

    #[test]
    fn preserves_daily_intent_across_spring_gap() {
        let calendar = daily(2024, 3, 9);
        let clock = 9_000_000_000_000;

        let rule = CivilRecurrence::new(
            calendar,
            clock,
            false,
            "America/New_York",
            GapPolicy::Skip,
            FoldPolicy::Both,
        ).unwrap();

        let first = rule.occurrence(0).unwrap().selected()[0];

        assert_eq!(
            rule.occurrence(1),
            Ok(CivilOccurrence::SkippedGap)
        );

        let third = rule.occurrence(2).unwrap().selected()[0];

        let projected = project_civil_nearest_nanosecond(
            third,
            CalendarKind::Gregorian,
            "America/New_York",
        ).unwrap();

        assert_eq!(projected.clock.date.day, 11);
        assert_eq!(projected.clock.nanosecond_of_day, clock);

        assert_eq!(
            Duration::between(first, third)
                .to_nanoseconds()
                .rounded(Rounding::NearestTiesEven)
                .unwrap(),
            47 * 3600 * 1_000_000_000u128
        );

        let reject = CivilRecurrence::new(
            calendar,
            clock,
            false,
            "America/New_York",
            GapPolicy::Reject,
            FoldPolicy::Both,
        ).unwrap();

        assert_eq!(
            reject.occurrence(1),
            Err(CivilRecurrenceError::NonexistentClock)
        );
    }

    #[test]
    fn preserves_every_fold_selection_policy() {
        let calendar = daily(2024, 11, 2);
        let clock = 5_400_000_000_000;

        for selection in [
            FoldPolicy::Earlier,
            FoldPolicy::Later,
            FoldPolicy::Both,
            FoldPolicy::Reject,
        ] {
            let rule = CivilRecurrence::new(
                calendar,
                clock,
                false,
                "America/New_York",
                GapPolicy::Reject,
                selection,
            ).unwrap();

            let result = rule.occurrence(1);

            if selection == FoldPolicy::Reject {
                assert_eq!(
                    result,
                    Err(CivilRecurrenceError::AmbiguousClock)
                );

                continue;
            }

            let occurrence = result.unwrap();

            let CivilOccurrence::Ambiguous {
                earlier,
                later,
                selection: actual,
            } = occurrence else {
                panic!("Expected two civil candidates");
            };

            assert_eq!(actual, selection);

            assert_eq!(
                earlier.coordinate(),
                824_072_409_282_841_442_215_588_846_560
            );

            assert_eq!(
                later.coordinate(),
                824_073_815_747_735_949_561_425_459_092
            );

            let expected = match selection {
                FoldPolicy::Earlier => vec![earlier],
                FoldPolicy::Later => vec![later],
                FoldPolicy::Both => vec![earlier, later],
                FoldPolicy::Reject => unreachable!(),
            };

            assert_eq!(occurrence.selected(), expected);
        }
    }

    #[test]
    fn preserves_inserted_second_recurrence_intent() {
        let calendar = daily(2016, 12, 31);

        let rule = CivilRecurrence::new(
            calendar,
            86_399_123_456_789,
            true,
            "UTC",
            GapPolicy::Skip,
            FoldPolicy::Both,
        ).unwrap();

        let occurrence = rule.occurrence(0).unwrap();

        let selected = occurrence.selected();

        assert_eq!(selected.len(), 1);

        let projected = project_civil_nearest_nanosecond(
            selected[0],
            CalendarKind::Gregorian,
            "UTC",
        ).unwrap();

        assert!(projected.clock.inserted_second);

        assert_eq!(
            projected.clock.nanosecond_of_day,
            86_399_123_456_789
        );

        assert_eq!(
            rule.occurrence(1),
            Ok(CivilOccurrence::SkippedGap)
        );
    }
}
