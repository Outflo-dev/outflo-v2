use outflo::derivation::time::{
    Instant,
    quantity::Duration,
    recurrence::*,
};

fn fixed(
    anchor: Instant,
    step: u128,
    backward: bool,
    start: u128,
    end: u128,
) -> RecurrenceSlice {
    RecurrenceSlice::Fixed {
        rule: FixedRecurrence::new(
            anchor,
            Duration::from_outfloseconds(step),
            backward,
        ).unwrap(),
        start,
        end,
    }
}

fn rules() -> [RecurrenceSlice; 2] {
    [
        fixed(Instant::ZERO, 10, false, 0, 4),
        fixed(Instant::from_coordinate(40), 20, true, 0, 2),
    ]
}

fn coordinates(result: &CompoundResult) -> Vec<i128> {
    result.selected.iter()
        .map(|item| item.instant.coordinate())
        .collect()
}

#[test]
fn preserves_union_and_independent_identity() {
    let result = compose_recurrences(
        &rules(),
        CompoundOperation::Union,
        8,
    ).unwrap();

    assert_eq!(
        coordinates(&result),
        vec![0, 10, 20, 30, 40]
    );

    assert_eq!(result.evidence.len(), 8);
    assert_eq!(result.selected[2].evidence, vec![2, 6]);
    assert_eq!(result.evidence[2].branch, 0);
    assert_eq!(result.evidence[6].branch, 1);

    assert_eq!(
        result.evidence[2].index,
        OccurrenceIndex::Fixed(2)
    );

    assert_eq!(
        result.evidence[6].index,
        OccurrenceIndex::Fixed(1)
    );
}

#[test]
fn preserves_intersection_and_directed_difference() {
    let rules = rules();

    let intersection = compose_recurrences(
        &rules,
        CompoundOperation::Intersection,
        8,
    ).unwrap();

    assert_eq!(
        coordinates(&intersection),
        vec![0, 20, 40]
    );

    let difference = compose_recurrences(
        &rules,
        CompoundOperation::Difference,
        8,
    ).unwrap();

    assert_eq!(
        coordinates(&difference),
        vec![10, 30]
    );

    assert_eq!(difference.evidence.len(), 8);

    let reverse = [rules[1].clone(), rules[0].clone()];

    assert!(
        compose_recurrences(
            &reverse,
            CompoundOperation::Difference,
            8,
        ).unwrap().selected.is_empty()
    );
}

#[test]
fn enforces_evaluation_boundaries() {
    assert_eq!(
        compose_recurrences(
            &[],
            CompoundOperation::Union,
            10,
        ),
        Err(CompoundError::EmptyRules)
    );

    assert_eq!(
        compose_recurrences(
            &rules(),
            CompoundOperation::Union,
            7,
        ),
        Err(CompoundError::BudgetExceeded)
    );

    assert_eq!(
        compose_recurrences(
            &[fixed(Instant::ZERO, 1, false, 2, 1)],
            CompoundOperation::Union,
            10,
        ),
        Err(CompoundError::InvalidRange { branch: 0 })
    );

    assert_eq!(
        compose_recurrences(
            &[fixed(
                Instant::MIN,
                1,
                false,
                0,
                u128::MAX,
            )],
            CompoundOperation::Union,
            usize::MAX,
        ),
        Err(CompoundError::BudgetExceeded)
    );
}

#[test]
fn preserves_failed_occurrence_identity() {
    assert_eq!(
        compose_recurrences(
            &[
                fixed(Instant::ZERO, 1, false, 0, 0),
                fixed(Instant::MAX, 1, false, 0, 1),
            ],
            CompoundOperation::Union,
            3,
        ),
        Err(CompoundError::Fixed {
            branch: 1,
            index: 1,
            error: RecurrenceError::OutsideDomain,
        })
    );
}

#[test]
fn preserves_terminal_coordinate() {
    let result = compose_recurrences(
        &[fixed(
            Instant::MIN,
            1,
            false,
            u128::MAX - 1,
            u128::MAX,
        )],
        CompoundOperation::Union,
        2,
    ).unwrap();

    assert_eq!(result.selected.len(), 2);
    assert_eq!(result.selected[1].instant, Instant::MAX);

    assert_eq!(
        result.evidence[1].index,
        OccurrenceIndex::Fixed(u128::MAX)
    );
}

#[test]
fn exercises_and_measures_compound_resolution() {
    use outflo::diagnostics::process_resources;
    use std::time::Instant as MonotonicInstant;

    let rules = [
        fixed(Instant::ZERO, 1, false, 0, 9_999),

        fixed(
            Instant::from_coordinate(5_000),
            1, false, 0, 9_999,
        ),
    ];

    let before = process_resources();
    let start = MonotonicInstant::now();

    let result = compose_recurrences(
        &rules,
        CompoundOperation::Union,
        20_000,
    ).unwrap();

    assert_eq!(result.evidence.len(), 20_000);
    assert_eq!(result.selected.len(), 15_000);

    for (index, item) in result.selected.iter().enumerate() {
        assert_eq!(
            item.instant.coordinate(),
            index as i128
        );

        let expected =
            if (5_000..10_000).contains(&index) {
                2
            } else {
                1
            };

        assert_eq!(item.evidence.len(), expected);
    }

    println!("Evaluated indexes: 20000");
    println!("Unique coordinates: 15000");
    println!("Coincident coordinates: 5000");
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
}

#[cfg(feature = "human-civil")]
mod civil {
    use super::*;

    use outflo::derivation::time::resolution::calendar::{
        CalendarDate,
        CalendarKind,
        arithmetic::CalendarUnit,
    };

    fn daily(
        year: i32,
        month: u8,
        day: u8,
        clock: u64,
        timezone: &str,
        gap: GapPolicy,
    ) -> CivilRecurrence {
        let calendar = CalendarRecurrence::new(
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
        ).unwrap();

        CivilRecurrence::new(
            calendar,
            clock,
            false,
            timezone,
            gap,
            FoldPolicy::Both,
        ).unwrap()
    }

    #[test]
    fn preserves_folds_and_skipped_occurrences() {
        let fold = daily(
            2024, 11, 2,
            5_400_000_000_000,
            "America/New_York",
            GapPolicy::Reject,
        );

        let result = compose_recurrences(
            &[RecurrenceSlice::Civil {
                rule: fold,
                start: 0,
                end: 2,
            }],
            CompoundOperation::Union,
            3,
        ).unwrap();

        assert_eq!(result.evidence.len(), 3);
        assert_eq!(result.selected.len(), 4);

        assert!(matches!(
            result.evidence[1].result,
            ResolvedOccurrence::Civil(
                CivilOccurrence::Ambiguous { .. }
            )
        ));

        let skip = daily(
            2024, 3, 9,
            9_000_000_000_000,
            "America/New_York",
            GapPolicy::Skip,
        );

        let result = compose_recurrences(
            &[RecurrenceSlice::Civil {
                rule: skip,
                start: 0,
                end: 2,
            }],
            CompoundOperation::Union,
            3,
        ).unwrap();

        assert_eq!(result.evidence.len(), 3);
        assert_eq!(result.selected.len(), 2);

        assert_eq!(
            result.evidence[1].result,
            ResolvedOccurrence::Civil(
                CivilOccurrence::SkippedGap
            )
        );
    }

    #[test]
    fn distinguishes_coincident_indexes_from_branches() {
        let rule = daily(
            2011, 12, 29,
            43_200_000_000_000,
            "Pacific/Apia",
            GapPolicy::ShiftForward,
        );

        let shifted = rule.occurrence(1)
            .unwrap().selected()[0];

        let ordinary = rule.occurrence(2)
            .unwrap().selected()[0];

        assert_eq!(shifted, ordinary);

        let slice = RecurrenceSlice::Civil {
            rule,
            start: 1,
            end: 2,
        };

        let unrelated = fixed(
            Instant::ZERO, 1, false, 0, 0
        );

        let empty = compose_recurrences(
            &[slice.clone(), unrelated],
            CompoundOperation::Intersection,
            3,
        ).unwrap();

        assert!(empty.selected.is_empty());

        let matching = fixed(
            ordinary, 1, false, 0, 0
        );

        let shared = compose_recurrences(
            &[slice, matching],
            CompoundOperation::Intersection,
            3,
        ).unwrap();

        assert_eq!(shared.selected.len(), 1);
        assert_eq!(shared.selected[0].instant, ordinary);

        assert_eq!(
            shared.selected[0].evidence,
            vec![0, 1, 2]
        );
    }
}
