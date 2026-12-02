use outflo::derivation::time::{
    Instant,
    quantity::Duration,

    interval::{
        Interval,
        CoordinateSpan,
        CoordinateSet,
    },

    recurrence::*,
};

fn instant(coordinate: i128) -> Instant {
    Instant::from_coordinate(coordinate)
}

fn fixed(
    anchor: Instant,
    step: u128,
    backward: bool,
) -> FixedRecurrence {
    FixedRecurrence::new(
        anchor,
        Duration::from_outfloseconds(step),
        backward,
    ).unwrap()
}

fn coordinates(result: &CompoundResult) -> Vec<i128> {
    result.selected.iter()
        .map(|occurrence| {
            occurrence.instant.coordinate()
        })
        .collect()
}

fn disjoint_window() -> CoordinateSet {
    CoordinateSet::from_intervals(&[
        Interval::new(
            instant(10),
            instant(20),
        ).unwrap(),

        Interval::new(
            instant(30),
            instant(41),
        ).unwrap(),
    ])
}

#[test]
fn discovers_exact_disjoint_index_ranges() {
    let rule = fixed(Instant::ZERO, 10, false);
    let window = disjoint_window();

    assert_eq!(
        fixed_indexes_in_window(rule, &window),
        vec![
            FixedIndexRange {
                first: 1,
                last: 1,
            },

            FixedIndexRange {
                first: 3,
                last: 4,
            },
        ]
    );

    let result = enumerate_fixed_in_window(
        rule, &window, 3
    ).unwrap();

    assert_eq!(
        coordinates(&result),
        vec![10, 30, 40]
    );

    assert_eq!(result.evidence.len(), 3);

    for (entry, index) in result.evidence
        .iter()
        .zip([1, 3, 4])
    {
        assert_eq!(entry.branch, 0);

        assert_eq!(
            entry.index,
            OccurrenceIndex::Fixed(index)
        );
    }
}

#[test]
fn preserves_backward_index_identity() {
    let rule = fixed(instant(40), 10, true);

    let result = enumerate_fixed_in_window(
        rule,
        &disjoint_window(),
        3,
    ).unwrap();

    assert_eq!(
        coordinates(&result),
        vec![10, 30, 40]
    );

    assert_eq!(result.evidence.len(), 3);

    for (entry, index) in result.evidence
        .iter()
        .zip([0, 1, 3])
    {
        assert_eq!(entry.branch, 0);

        assert_eq!(
            entry.index,
            OccurrenceIndex::Fixed(index)
        );
    }

    assert_eq!(result.selected[0].evidence, vec![2]);
    assert_eq!(result.selected[2].evidence, vec![0]);
}

#[test]
fn discovers_remote_occurrences_without_prefix_evaluation() {
    use std::time::Instant as MonotonicInstant;

    let rule = fixed(Instant::ZERO, 10, false);

    let remote: i128 =
        1_000_000_000_000_000_000_000_000;

    let window = CoordinateSet::new(vec![
        CoordinateSpan::new(
            instant(remote + 1),
            instant(remote + 39),
        ).unwrap(),
    ]);

    let start = MonotonicInstant::now();

    let result = enumerate_fixed_in_window(
        rule, &window, 3
    ).unwrap();

    assert_eq!(
        coordinates(&result),
        vec![
            remote + 10,
            remote + 20,
            remote + 30,
        ]
    );

    assert_eq!(result.evidence.len(), 3);

    assert_eq!(
        result.evidence[0].index,
        OccurrenceIndex::Fixed(
            remote as u128 / 10 + 1
        )
    );

    println!(
        "First participating index: {}",
        remote as u128 / 10 + 1
    );

    println!("Evaluated indexes: 3");
    println!("Elapsed: {:?}", start.elapsed());
}

#[test]
fn preserves_terminal_coordinate_membership() {
    let rule = fixed(Instant::MIN, 1, false);

    let window = CoordinateSet::new(vec![
        CoordinateSpan::new(
            Instant::MAX,
            Instant::MAX,
        ).unwrap(),
    ]);

    let result = enumerate_fixed_in_window(
        rule, &window, 1
    ).unwrap();

    assert_eq!(result.selected.len(), 1);
    assert_eq!(result.selected[0].instant, Instant::MAX);

    assert_eq!(
        result.evidence[0].index,
        OccurrenceIndex::Fixed(u128::MAX)
    );

    let reverse = fixed(Instant::MAX, 1, true);

    let window = CoordinateSet::new(vec![
        CoordinateSpan::new(
            Instant::MIN,
            Instant::MIN,
        ).unwrap(),
    ]);

    let result = enumerate_fixed_in_window(
        reverse, &window, 1
    ).unwrap();

    assert_eq!(result.selected[0].instant, Instant::MIN);

    assert_eq!(
        result.evidence[0].index,
        OccurrenceIndex::Fixed(u128::MAX)
    );
}

#[test]
fn enforces_empty_membership_and_evaluation_budget() {
    let rule = fixed(Instant::ZERO, 10, false);

    for window in [
        CoordinateSet::default(),

        CoordinateSet::new(vec![
            CoordinateSpan::new(
                instant(-20),
                instant(-1),
            ).unwrap()
        ]),

        CoordinateSet::new(vec![
            CoordinateSpan::new(
                instant(1),
                instant(9),
            ).unwrap()
        ]),
    ] {
        let result = enumerate_fixed_in_window(
            rule, &window, 0
        ).unwrap();

        assert!(result.selected.is_empty());
        assert!(result.evidence.is_empty());
    }

    assert_eq!(
        enumerate_fixed_in_window(
            rule,
            &disjoint_window(),
            2,
        ),
        Err(CompoundError::BudgetExceeded)
    );

    assert_eq!(
        enumerate_fixed_in_window(
            fixed(Instant::MIN, 1, false),
            &CoordinateSet::full(),
            usize::MAX,
        ),
        Err(CompoundError::BudgetExceeded)
    );
}

#[cfg(feature = "human-civil")]
mod civil {
    use super::*;

    use outflo::derivation::time::resolution::calendar::{
        CalendarDate,
        CalendarKind,
        arithmetic::CalendarUnit,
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

    fn daily(
        anchor: CalendarDate,
        clock: u64,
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
            false,
            zone,
            gap,
            FoldPolicy::Both,
        ).unwrap()
    }

    fn singleton(instant: Instant) -> CoordinateSet {
        CoordinateSet::new(vec![
            CoordinateSpan::new(
                instant,
                instant,
            ).unwrap()
        ])
    }

    #[test]
    fn selects_one_fold_candidate_inside_window() {
        let rule = daily(
            date(2024, 11, 3),
            5_400_000_000_000,
            "America/New_York",
            GapPolicy::Reject,
        );

        let occurrence = rule.occurrence(0).unwrap();

        let CivilOccurrence::Ambiguous {
            earlier,
            later,
            ..
        } = occurrence else {
            panic!("Expected fold");
        };

        let result = enumerate_civil_in_window(
            &rule,
            0,
            0,
            &singleton(later),
            1,
        ).unwrap();

        assert_eq!(result.selected.len(), 1);
        assert_eq!(result.selected[0].instant, later);
        assert_eq!(result.selected[0].evidence, vec![0]);
        assert_eq!(result.evidence.len(), 1);

        assert_eq!(
            result.evidence[0].result,
            ResolvedOccurrence::Civil(occurrence)
        );

        assert_ne!(
            result.selected[0].instant,
            earlier
        );
    }

    #[test]
    fn preserves_displaced_and_excluded_occurrence_identity() {
        let rule = daily(
            date(2011, 12, 29),
            43_200_000_000_000,
            "Pacific/Apia",
            GapPolicy::ShiftForward,
        );

        let target = rule.occurrence(1)
            .unwrap().selected()[0];

        let window = singleton(target);

        let result = enumerate_civil_in_window(
            &rule,
            0,
            2,
            &window,
            3,
        ).unwrap();

        assert_eq!(result.selected.len(), 1);
        assert_eq!(result.evidence.len(), 3);

        // Two independent dates occupy one coordinate.
        assert_eq!(
            result.selected[0].evidence,
            vec![1, 2]
        );

        let rule = rule.with_excluded_dates(
            CalendarDateExclusions::new(&[
                date(2011, 12, 31)
            ]).unwrap()
        );

        let result = enumerate_civil_in_window(
            &rule,
            0,
            2,
            &window,
            3,
        ).unwrap();

        assert_eq!(result.selected.len(), 1);
        assert_eq!(result.selected[0].instant, target);
        assert_eq!(result.selected[0].evidence, vec![1]);
        assert_eq!(result.evidence.len(), 3);

        assert_eq!(
            result.evidence[2].result,
            ResolvedOccurrence::Civil(
                CivilOccurrence::SkippedExcludedDate(
                    date(2011, 12, 31)
                )
            )
        );
    }

    #[test]
    fn preserves_civil_failure_and_budget_semantics() {
        let rule = daily(
            date(2024, 3, 9),
            9_000_000_000_000,
            "America/New_York",
            GapPolicy::Reject,
        );

        let target = rule.occurrence(0)
            .unwrap().selected()[0];

        let window = singleton(target);

        assert_eq!(
            enumerate_civil_in_window(
                &rule, 0, 2, &window, 2
            ),
            Err(CompoundError::BudgetExceeded)
        );

        // A failed candidate cannot silently disappear
        // simply because other candidates are selected.
        assert_eq!(
            enumerate_civil_in_window(
                &rule, 0, 2, &window, 3
            ),
            Err(CompoundError::Civil {
                branch: 0,
                index: 1,
                error:
                    CivilRecurrenceError::NonexistentClock,
            })
        );

        assert_eq!(
            enumerate_civil_in_window(
                &rule, 2, 1, &window, 3
            ),
            Err(CompoundError::InvalidRange {
                branch: 0,
            })
        );
    }
}
