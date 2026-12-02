#![cfg(feature = "human-civil")]

use outflo::derivation::time::{
    Instant,
    interval::{CoordinateSpan, CoordinateSet},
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

const NOON: u64 = 43_200_000_000_000;

fn date(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate {
        calendar: CalendarKind::Gregorian,
        extended_year: year,
        month_number: month,
        leap_month: false,
        day,
    }
}

fn rule(
    anchor: CalendarDate,
    unit: CalendarUnit,
    step: u32,
    clock: u64,
    zone: &str,
    gap: GapPolicy,
) -> CivilRecurrence {
    CivilRecurrence::new(
        CalendarRecurrence::new(
            anchor,
            unit,
            step,
            InvalidDatePolicy::Constrain,
        ).unwrap(),
        clock,
        false,
        zone,
        gap,
        FoldPolicy::Both,
    ).unwrap()
}

fn daily(
    anchor: CalendarDate,
    zone: &str,
    gap: GapPolicy,
) -> CivilRecurrence {
    rule(
        anchor,
        CalendarUnit::Day,
        1,
        NOON,
        zone,
        gap,
    )
}

fn singleton(instant: Instant) -> CoordinateSet {
    CoordinateSet::new(vec![
        CoordinateSpan::new(instant, instant).unwrap()
    ])
}

fn coordinates(result: &CompoundResult) -> Vec<Instant> {
    result.selected.iter()
        .map(|item| item.instant)
        .collect()
}

fn indexes(result: &CompoundResult) -> Vec<i64> {
    let mut indexes = Vec::new();

    for item in &result.selected {
        for &link in &item.evidence {
            let evidence = result.evidence[link];

            assert_eq!(evidence.branch, 0);

            let OccurrenceIndex::Civil(index) =
                evidence.index
            else {
                panic!("Expected civil index");
            };

            indexes.push(index);
        }
    }

    indexes.sort_unstable();
    indexes.dedup();
    indexes
}

#[test]
fn discovers_remote_signed_indexes() {
    let rule = daily(
        date(2000, 1, 1),
        "UTC",
        GapPolicy::Reject,
    );

    for index in [-10_000i64, 8_000] {
        let target = rule.occurrence(index)
            .unwrap().selected()[0];

        let result = discover_civil_in_window(
            &rule,
            &singleton(target),
            10,
        ).unwrap();

        assert_eq!(coordinates(&result), vec![target]);
        assert_eq!(indexes(&result), vec![index]);
        assert!(result.evidence.len() <= 7);
    }
}

#[test]
fn discovers_nonunit_steps() {
    for (unit, step) in [
        (CalendarUnit::Day, 3),
        (CalendarUnit::Week, 2),
        (CalendarUnit::Month, 2),
        (CalendarUnit::Year, 2),
    ] {
        let rule = rule(
            date(2020, 1, 31),
            unit,
            step,
            NOON,
            "UTC",
            GapPolicy::Reject,
        );

        for index in [-2i64, 0, 2] {
            let target = rule.occurrence(index)
                .unwrap().selected()[0];

            let result = discover_civil_in_window(
                &rule,
                &singleton(target),
                20,
            ).unwrap();

            assert_eq!(
                coordinates(&result),
                vec![target]
            );

            assert_eq!(indexes(&result), vec![index]);
        }
    }
}

#[test]
fn preserves_displaced_occurrence_identities() {
    let rule = daily(
        date(2011, 12, 29),
        "Pacific/Apia",
        GapPolicy::ShiftForward,
    );

    let target = rule.occurrence(1)
        .unwrap().selected()[0];

    assert_eq!(
        target,
        rule.occurrence(2).unwrap().selected()[0]
    );

    let result = discover_civil_in_window(
        &rule,
        &singleton(target),
        10,
    ).unwrap();

    assert_eq!(result.selected.len(), 1);
    assert_eq!(indexes(&result), vec![1, 2]);
    assert_eq!(result.selected[0].evidence.len(), 2);
}

#[test]
fn discovers_individual_fold_candidates() {
    let rule = rule(
        date(2024, 11, 3),
        CalendarUnit::Day,
        1,
        5_400_000_000_000,
        "America/New_York",
        GapPolicy::Skip,
    );

    let occurrence = rule.occurrence(0).unwrap();

    let CivilOccurrence::Ambiguous {
        earlier,
        later,
        ..
    } = occurrence else {
        panic!("Expected fold");
    };

    for target in [earlier, later] {
        let result = discover_civil_in_window(
            &rule,
            &singleton(target),
            10,
        ).unwrap();

        assert_eq!(coordinates(&result), vec![target]);
        assert_eq!(indexes(&result), vec![0]);

        let link = result.selected[0].evidence[0];

        assert_eq!(
            result.evidence[link].result,
            ResolvedOccurrence::Civil(occurrence)
        );
    }
}

#[test]
fn normalizes_disjoint_candidate_ranges() {
    let rule = daily(
        date(2024, 1, 1),
        "UTC",
        GapPolicy::Reject,
    );

    let mut spans = Vec::new();

    for index in [0, 1, 100] {
        let target = rule.occurrence(index)
            .unwrap().selected()[0];

        spans.push(
            CoordinateSpan::new(target, target)
                .unwrap()
        );
    }

    let window = CoordinateSet::new(spans);

    let ranges =
        civil_candidate_indexes_in_window(
            &rule, &window
        ).unwrap();

    assert_eq!(ranges.len(), 2);

    let result = discover_civil_in_window(
        &rule, &window, 20
    ).unwrap();

    assert_eq!(indexes(&result), vec![0, 1, 100]);
    assert_eq!(result.selected.len(), 3);

    for pair in result.evidence.windows(2) {
        let OccurrenceIndex::Civil(first) =
            pair[0].index else {
                panic!("Expected civil index");
            };

        let OccurrenceIndex::Civil(second) =
            pair[1].index else {
                panic!("Expected civil index");
            };

        assert!(first < second);
    }

    assert_eq!(
        discover_civil_in_window(&rule, &window, 1),
        Err(CivilDiscoveryError::Compound(
            CompoundError::BudgetExceeded
        ))
    );
}

#[test]
fn preserves_reference_and_rejection_boundaries() {
    let ordinary = daily(
        date(2024, 1, 1),
        "UTC",
        GapPolicy::Reject,
    );

    let result = discover_civil_in_window(
        &ordinary,
        &CoordinateSet::default(),
        0,
    ).unwrap();

    assert!(result.evidence.is_empty());
    assert!(result.selected.is_empty());

    assert!(
        discover_civil_in_window(
            &ordinary,
            &singleton(Instant::MAX),
            100,
        ).is_err()
    );

    let rejecting = rule(
        date(2024, 3, 9),
        CalendarUnit::Day,
        1,
        9_000_000_000_000,
        "America/New_York",
        GapPolicy::Reject,
    );

    let target = rejecting.occurrence(0)
        .unwrap().selected()[0];

    assert_eq!(
        discover_civil_in_window(
            &rejecting,
            &singleton(target),
            20,
        ),
        Err(CivilDiscoveryError::Compound(
            CompoundError::Civil {
                branch: 0,
                index: 1,
                error:
                    CivilRecurrenceError::NonexistentClock,
            }
        ))
    );
}

#[test]
fn verifies_discovery_across_all_calendars() {
    let mjd = calendar_date_to_mjd(
        date(2010, 1, 15)
    ).unwrap();

    let mut evaluations = 0;

    for &calendar in SUPPORTED_CALENDARS {
        let anchor =
            calendar_date_from_mjd(mjd, calendar)
                .unwrap();

        for unit in [
            CalendarUnit::Day,
            CalendarUnit::Week,
            CalendarUnit::Month,
            CalendarUnit::Year,
        ] {
            let rule = rule(
                anchor,
                unit,
                1,
                NOON,
                "UTC",
                GapPolicy::Skip,
            );

            for index in [-3i64, 0, 3] {
                let target = rule.occurrence(index)
                    .unwrap().selected()[0];

                let window = singleton(target);

                let discovered =
                    discover_civil_in_window(
                        &rule,
                        &window,
                        20,
                    ).unwrap();

                let explicit =
                    enumerate_civil_in_window(
                        &rule,
                        -8,
                        8,
                        &window,
                        17,
                    ).unwrap();

                assert_eq!(
                    coordinates(&discovered),
                    coordinates(&explicit)
                );

                assert_eq!(
                    indexes(&discovered),
                    indexes(&explicit)
                );

                assert!(
                    indexes(&discovered).contains(&index)
                );

                evaluations += 1;
            }
        }
    }

    assert_eq!(
        evaluations,
        SUPPORTED_CALENDARS.len() * 4 * 3
    );

    println!(
        "Cross-calendar discovery evaluations: {evaluations}"
    );
}
