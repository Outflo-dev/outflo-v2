use outflo::derivation::time::{
    Instant,
    quantity::Duration,

    interval::{
        Interval,
        CoordinateSet,
    },

    recurrence::*,
};

fn instant(coordinate: i128) -> Instant {
    Instant::from_coordinate(coordinate)
}

fn fixed(
    anchor: i128,
    step: u128,
    end: u128,
) -> RecurrenceSlice {
    RecurrenceSlice::Fixed {
        rule: FixedRecurrence::new(
            instant(anchor),
            Duration::from_outfloseconds(step),
            false,
        ).unwrap(),
        start: 0,
        end,
    }
}

fn coordinates(
    occurrences: &[CompoundOccurrence],
) -> Vec<i128> {
    occurrences.iter()
        .map(|item| item.instant.coordinate())
        .collect()
}

fn compound() -> CompoundResult {
    compose_recurrences(
        &[
            fixed(0, 10, 4),
            fixed(0, 20, 2),
        ],
        CompoundOperation::Union,
        8,
    ).unwrap()
}

#[test]
fn preserves_exact_coordinate_exclusion_boundaries() {
    let original = compound();

    let exclusions = CoordinateSet::from_intervals(&[
        Interval::new(
            instant(10),
            instant(30),
        ).unwrap()
    ]);

    let result = apply_coordinate_exclusions(
        original.clone(),
        &exclusions,
    );

    assert_eq!(
        coordinates(&result.selected),
        vec![0, 30, 40]
    );

    assert_eq!(
        coordinates(&result.excluded),
        vec![10, 20]
    );

    assert_eq!(result.evidence, original.evidence);

    // Coordinate 20 has two independent identities.
    assert_eq!(
        result.excluded[1].evidence,
        vec![2, 6]
    );
}

#[test]
fn preserves_empty_and_full_exclusions() {
    let original = compound();

    let empty = apply_coordinate_exclusions(
        original.clone(),
        &CoordinateSet::new(Vec::new()),
    );

    assert_eq!(empty.selected, original.selected);
    assert!(empty.excluded.is_empty());
    assert_eq!(empty.evidence, original.evidence);

    let full = apply_coordinate_exclusions(
        original.clone(),
        &CoordinateSet::full(),
    );

    assert!(full.selected.is_empty());
    assert_eq!(full.excluded, original.selected);
    assert_eq!(full.evidence, original.evidence);
}

#[test]
fn excludes_only_selected_compound_membership() {
    let result = compose_recurrences(
        &[
            fixed(0, 10, 4),
            fixed(0, 20, 2),
        ],
        CompoundOperation::Difference,
        8,
    ).unwrap();

    assert_eq!(
        coordinates(&result.selected),
        vec![10, 30]
    );

    let filtered = apply_coordinate_exclusions(
        result,
        &CoordinateSet::full(),
    );

    assert!(filtered.selected.is_empty());

    assert_eq!(
        coordinates(&filtered.excluded),
        vec![10, 30]
    );

    // Source evidence remains complete even when
    // neither composition nor exclusion selects it.
    assert_eq!(filtered.evidence.len(), 8);
}

#[cfg(feature = "human-calendar")]
mod calendar {
    use super::*;

    use outflo::derivation::time::resolution::calendar::{
        CalendarDate,
        CalendarKind,
        SUPPORTED_CALENDARS,
        calendar_date_to_mjd,
        calendar_date_from_mjd,
    };

    pub fn date(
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

    #[test]
    fn preserves_calendar_independent_day_identity() {
        let original = date(2024, 3, 10);
        let mjd = calendar_date_to_mjd(original)
            .unwrap();

        let mut representations = Vec::new();

        for &calendar in SUPPORTED_CALENDARS {
            representations.push(
                calendar_date_from_mjd(mjd, calendar)
                    .unwrap()
            );
        }

        let exclusions =
            CalendarDateExclusions::new(&representations)
                .unwrap();

        assert_eq!(exclusions.len(), 1);

        for &representation in &representations {
            assert!(
                exclusions.contains(representation)
                    .unwrap()
            );

            let next = calendar_date_from_mjd(
                mjd + 1,
                representation.calendar,
            ).unwrap();

            assert!(!exclusions.contains(next).unwrap());
        }

        println!(
            "Equivalent calendar representations: {}",
            representations.len()
        );
    }

    #[test]
    fn rejects_invalid_calendar_exclusions() {
        assert!(
            CalendarDateExclusions::new(&[
                date(2024, 2, 30)
            ]).is_err()
        );

        let empty = CalendarDateExclusions::default();

        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);

        assert!(
            !empty.contains(date(2024, 3, 10))
                .unwrap()
        );
    }
}

#[cfg(feature = "human-civil")]
mod civil {
    use super::*;
    use super::calendar::date;

    use outflo::derivation::time::resolution::{
        calendar::{
            CalendarDate,
            arithmetic::CalendarUnit,
        },
    };

    fn daily(
        anchor: CalendarDate,
        clock: u64,
        timezone: &str,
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
            timezone,
            gap,
            FoldPolicy::Both,
        ).unwrap()
    }

    #[test]
    fn excludes_intended_dates_before_civil_resolution() {
        let anchor = date(2024, 3, 9);
        let excluded = date(2024, 3, 10);

        let rule = daily(
            anchor,
            9_000_000_000_000,
            "America/New_York",
            GapPolicy::Reject,
        ).with_excluded_dates(
            CalendarDateExclusions::new(&[excluded])
                .unwrap()
        );

        assert_eq!(
            rule.occurrence(1),
            Ok(CivilOccurrence::SkippedExcludedDate(
                excluded
            ))
        );

        assert!(matches!(
            rule.occurrence(2).unwrap(),
            CivilOccurrence::Unique(_)
        ));

        assert_eq!(rule.calendar().anchor(), anchor);

        let result = compose_recurrences(
            &[RecurrenceSlice::Civil {
                rule,
                start: 0,
                end: 2,
            }],
            CompoundOperation::Union,
            3,
        ).unwrap();

        assert_eq!(result.evidence.len(), 3);
        assert_eq!(result.selected.len(), 2);

        assert_eq!(
            result.evidence[1].index,
            OccurrenceIndex::Civil(1)
        );

        assert_eq!(
            result.evidence[1].result,
            ResolvedOccurrence::Civil(
                CivilOccurrence::SkippedExcludedDate(
                    excluded
                )
            )
        );
    }

    #[test]
    fn distinguishes_intended_and_displaced_dates() {
        let anchor = date(2011, 12, 29);

        let rule = daily(
            anchor,
            43_200_000_000_000,
            "Pacific/Apia",
            GapPolicy::ShiftForward,
        );

        let shifted = rule.occurrence(1)
            .unwrap().selected()[0];

        let ordinary = rule.occurrence(2)
            .unwrap().selected()[0];

        assert_eq!(shifted, ordinary);

        let excluded = rule.with_excluded_dates(
            CalendarDateExclusions::new(&[
                date(2011, 12, 31)
            ]).unwrap()
        );

        // Friday remains included even though its
        // resolved coordinate occupies Saturday.
        assert!(matches!(
            excluded.occurrence(1).unwrap(),
            CivilOccurrence::ShiftedForward(_)
        ));

        assert_eq!(
            excluded.occurrence(2),
            Ok(CivilOccurrence::SkippedExcludedDate(
                date(2011, 12, 31)
            ))
        );

        let result = compose_recurrences(
            &[RecurrenceSlice::Civil {
                rule: excluded,
                start: 1,
                end: 2,
            }],
            CompoundOperation::Union,
            2,
        ).unwrap();

        assert_eq!(result.selected.len(), 1);
        assert_eq!(result.selected[0].instant, shifted);
        assert_eq!(result.selected[0].evidence, vec![0]);
        assert_eq!(result.evidence.len(), 2);
    }

    #[test]
    fn excludes_one_fold_candidate_without_erasing_evidence() {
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
            panic!("Expected ambiguous civil occurrence");
        };

        let result = compose_recurrences(
            &[RecurrenceSlice::Civil {
                rule,
                start: 0,
                end: 0,
            }],
            CompoundOperation::Union,
            1,
        ).unwrap();

        let exclusions =
            CoordinateSet::from_intervals(&[
                Interval::new(earlier, later).unwrap()
            ]);

        let result = apply_coordinate_exclusions(
            result,
            &exclusions,
        );

        assert_eq!(result.selected.len(), 1);
        assert_eq!(result.excluded.len(), 1);

        assert_eq!(result.selected[0].instant, later);
        assert_eq!(result.excluded[0].instant, earlier);

        assert_eq!(result.selected[0].evidence, vec![0]);
        assert_eq!(result.excluded[0].evidence, vec![0]);

        assert_eq!(
            result.evidence[0].result,
            ResolvedOccurrence::Civil(occurrence)
        );
    }
}
