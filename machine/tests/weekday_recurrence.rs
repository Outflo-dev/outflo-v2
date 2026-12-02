#![cfg(feature = "human-calendar")]

use outflo::derivation::time::{
    recurrence::*,

    resolution::calendar::{
        CalendarDate,
        CalendarKind,
        SUPPORTED_CALENDARS,
        calendar_date_to_mjd,
        calendar_date_from_mjd,
        arithmetic::CalendarUnit,
    },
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

fn daily(anchor: CalendarDate) -> CalendarRecurrence {
    CalendarRecurrence::new(
        anchor,
        CalendarUnit::Day,
        1,
        InvalidDatePolicy::Reject,
    ).unwrap()
}

#[test]
fn rejects_invalid_weekday_selection() {
    assert_eq!(
        WeekdaySelector::new(&[], None),
        Err(WeekdaySelectorError::EmptySelection)
    );

    for invalid in [0, 8, 255] {
        assert_eq!(
            WeekdaySelector::new(&[invalid], None),
            Err(WeekdaySelectorError::InvalidWeekday)
        );
    }

    for invalid in [-6, 0, 6] {
        assert_eq!(
            WeekdaySelector::new(&[1], Some(invalid)),
            Err(WeekdaySelectorError::InvalidOrdinal)
        );
    }

    assert_eq!(
        WeekdaySelector::new(&[1, 3, 1], None),
        WeekdaySelector::new(&[3, 1], None)
    );
}

#[test]
fn preserves_indexes_across_all_calendars() {
    let selector =
        WeekdaySelector::new(&[1, 3, 5], None)
            .unwrap();

    // March 4, 2024 was Monday.
    let base = calendar_date_to_mjd(
        date(2024, 3, 4)
    ).unwrap();

    let mut count = 0;

    for &calendar in SUPPORTED_CALENDARS {
        let anchor =
            calendar_date_from_mjd(base, calendar)
                .unwrap();

        let rule = daily(anchor);

        for index in -14i64..=14 {
            let expected =
                calendar_date_from_mjd(
                    base + index,
                    calendar,
                ).unwrap();

            let result = select_calendar_occurrence(
                rule,
                index,
                Some(selector),
            ).unwrap();

            let selected =
                matches!(index.rem_euclid(7), 0 | 2 | 4);

            if selected {
                assert_eq!(
                    result,
                    CalendarSelection::Selected(expected)
                );
            } else {
                assert_eq!(
                    result,
                    CalendarSelection::ExcludedWeekday(
                        expected
                    )
                );
            }

            count += 1;
        }

        assert_eq!(rule.anchor(), anchor);
    }

    assert_eq!(
        count,
        SUPPORTED_CALENDARS.len() * 29
    );

    println!("Calendar weekday evaluations: {count}");
}

#[test]
fn selects_signed_monthly_weekday_ordinals() {
    let first =
        WeekdaySelector::new(&[1], Some(1)).unwrap();

    let third =
        WeekdaySelector::new(&[4], Some(3)).unwrap();

    let last =
        WeekdaySelector::new(&[5], Some(-1)).unwrap();

    let penultimate =
        WeekdaySelector::new(&[2], Some(-2)).unwrap();

    let fifth =
        WeekdaySelector::new(&[4], Some(5)).unwrap();

    assert!(first.matches(date(2024, 3, 4)).unwrap());
    assert!(!first.matches(date(2024, 3, 11)).unwrap());

    assert!(third.matches(date(2024, 3, 21)).unwrap());
    assert!(!third.matches(date(2024, 3, 28)).unwrap());

    assert!(last.matches(date(2024, 3, 29)).unwrap());
    assert!(!last.matches(date(2024, 3, 22)).unwrap());

    assert!(
        penultimate.matches(date(2024, 3, 19)).unwrap()
    );

    assert!(
        !penultimate.matches(date(2024, 3, 26)).unwrap()
    );

    assert!(fifth.matches(date(2024, 2, 29)).unwrap());
    assert!(!fifth.matches(date(2023, 2, 23)).unwrap());

    // Each selected weekday has its own ordinal.
    let first_each =
        WeekdaySelector::new(&[1, 3], Some(1))
            .unwrap();

    assert!(
        first_each.matches(date(2024, 3, 4)).unwrap()
    );

    assert!(
        first_each.matches(date(2024, 3, 6)).unwrap()
    );
}

#[test]
fn distinguishes_invalid_dates_from_excluded_weekdays() {
    let rule = CalendarRecurrence::new(
        date(2023, 1, 31),
        CalendarUnit::Month,
        1,
        InvalidDatePolicy::Skip,
    ).unwrap();

    let selector =
        WeekdaySelector::new(&[1], None).unwrap();

    assert_eq!(
        select_calendar_occurrence(
            rule, 0, Some(selector)
        ),
        Ok(CalendarSelection::ExcludedWeekday(
            date(2023, 1, 31)
        ))
    );

    assert_eq!(
        select_calendar_occurrence(
            rule, 1, Some(selector)
        ),
        Ok(CalendarSelection::SkippedCalendarDate)
    );

    assert_eq!(
        select_calendar_occurrence(rule, 2, None),
        Ok(CalendarSelection::Selected(
            date(2023, 3, 31)
        ))
    );
}

#[cfg(feature = "human-civil")]
mod civil {
    use super::*;

    use outflo::derivation::time::resolution::civil::
        project_civil_nearest_nanosecond;

    #[test]
    fn selects_intent_before_civil_resolution() {
        let rule = CivilRecurrence::new(
            daily(date(2024, 3, 9)),
            9_000_000_000_000,
            false,
            "America/New_York",
            GapPolicy::Reject,
            FoldPolicy::Both,
        ).unwrap()
        .with_weekdays(
            WeekdaySelector::new(&[1], None).unwrap()
        );

        // Sunday contains a nonexistent 02:30.
        // It is excluded before civil resolution.
        assert_eq!(
            rule.occurrence(1),
            Ok(CivilOccurrence::SkippedWeekday(
                date(2024, 3, 10)
            ))
        );

        let occurrence = rule.occurrence(2).unwrap();

        assert!(matches!(
            occurrence,
            CivilOccurrence::Unique(_)
        ));

        assert_eq!(rule.calendar().anchor(), date(2024, 3, 9));
    }

    #[test]
    fn preserves_intended_weekday_after_displacement() {
        let rule = CivilRecurrence::new(
            daily(date(2011, 12, 29)),
            43_200_000_000_000,
            false,
            "Pacific/Apia",
            GapPolicy::ShiftForward,
            FoldPolicy::Both,
        ).unwrap()
        .with_weekdays(
            WeekdaySelector::new(&[5], None).unwrap()
        );

        // Friday's intended date did not exist.
        // Its occurrence resolves onto Saturday.
        let occurrence = rule.occurrence(1).unwrap();

        assert!(matches!(
            occurrence,
            CivilOccurrence::ShiftedForward(_)
        ));

        let projected = project_civil_nearest_nanosecond(
            occurrence.selected()[0],
            CalendarKind::Gregorian,
            "Pacific/Apia",
        ).unwrap();

        assert_eq!(
            projected.clock.date,
            date(2011, 12, 31)
        );

        // Saturday's independent occurrence remains
        // excluded by the original Friday selection.
        assert_eq!(
            rule.occurrence(2),
            Ok(CivilOccurrence::SkippedWeekday(
                date(2011, 12, 31)
            ))
        );
    }

    #[test]
    fn composes_weekday_selection_without_losing_indexes() {
        let rule = CivilRecurrence::new(
            daily(date(2024, 3, 4)),
            32_400_000_000_000,
            false,
            "America/New_York",
            GapPolicy::Reject,
            FoldPolicy::Both,
        ).unwrap()
        .with_weekdays(
            WeekdaySelector::new(
                &[1, 3, 5],
                None,
            ).unwrap()
        );

        let result = compose_recurrences(
            &[RecurrenceSlice::Civil {
                rule,
                start: 0,
                end: 6,
            }],
            CompoundOperation::Union,
            7,
        ).unwrap();

        assert_eq!(result.evidence.len(), 7);
        assert_eq!(result.selected.len(), 3);

        for (index, evidence)
            in result.evidence.iter().enumerate()
        {
            assert_eq!(
                evidence.index,
                OccurrenceIndex::Civil(index as i64)
            );

            let selected = matches!(index, 0 | 2 | 4);

            assert_eq!(
                !evidence.result.selected().is_empty(),
                selected
            );
        }

        assert_eq!(result.selected[0].evidence, vec![0]);
        assert_eq!(result.selected[1].evidence, vec![2]);
        assert_eq!(result.selected[2].evidence, vec![4]);
    }
}
