use outflo::derivation::time::{
    Instant,
    quantity::*,
    interval::*,
};

fn point(value: i128) -> Instant {
    Instant::from_coordinate(value)
}

fn interval(start: i128, end: i128) -> Interval {
    Interval::new(point(start), point(end)).unwrap()
}

fn duration(value: u128) -> Duration {
    Duration::from_outfloseconds(value)
}

#[test]
fn preserves_full_coordinate_span() {
    let full = Interval::new(
        Instant::MIN,
        Instant::MAX,
    ).unwrap();

    assert_eq!(full.duration(), Duration::MAX);

    assert!(full.contains(Instant::MIN));
    assert!(full.contains(Instant::ZERO));
    assert!(!full.contains(Instant::MAX));

    assert_eq!(
        Interval::from_start(
            Instant::MIN,
            Duration::MAX,
        ),
        Ok(full)
    );

    assert_eq!(
        Interval::until(
            Instant::MAX,
            Duration::MAX,
        ),
        Ok(full)
    );

    assert_eq!(
        Interval::new(Instant::MAX, Instant::MIN),
        Err(IntervalError::ReversedBoundaries)
    );

    assert_eq!(
        Interval::from_start(Instant::MAX, duration(1)),
        Err(IntervalError::OutsideDomain)
    );
}

#[test]
fn distinguishes_all_thirteen_relationships() {
    use IntervalRelation::*;

    let cases = [
        ((0, 2), (3, 5), Before),
        ((0, 2), (2, 5), Meets),
        ((0, 3), (2, 5), Overlaps),
        ((0, 3), (0, 5), Starts),
        ((1, 3), (0, 5), During),
        ((1, 5), (0, 5), Finishes),
        ((0, 5), (0, 5), Equals),
        ((0, 5), (1, 5), FinishedBy),
        ((0, 5), (1, 3), Contains),
        ((0, 5), (0, 3), StartedBy),
        ((2, 5), (0, 3), OverlappedBy),
        ((2, 5), (0, 2), MetBy),
        ((3, 5), (0, 2), After),
    ];

    for (a, b, expected) in cases {
        let a = interval(a.0, a.1);
        let b = interval(b.0, b.1);

        assert_eq!(a.relation(b), Some(expected));

        assert_eq!(
            b.relation(a),
            Some(expected.inverse())
        );

        assert_eq!(
            expected.inverse().inverse(),
            expected
        );
    }
}

#[test]
fn preserves_explicit_empty_interval_semantics() {
    let empty = interval(5, 5);
    let proper = interval(0, 10);

    assert!(empty.is_empty());
    assert_eq!(empty.duration(), Duration::ZERO);
    assert!(!empty.contains(point(5)));

    assert_eq!(empty.relation(proper), None);
    assert_eq!(proper.relation(empty), None);

    assert_eq!(empty.intersection(proper), None);
    assert_eq!(empty.gap(proper), None);

    assert_eq!(empty.union(proper), vec![proper]);
    assert_eq!(empty.difference(proper), vec![]);
    assert_eq!(proper.difference(empty), vec![proper]);

    assert!(proper.contains_interval(empty));

    assert!(
        interval(100, 110).contains_interval(empty)
    );

    assert_eq!(proper.hull(empty), Some(proper));
    assert_eq!(empty.hull(empty), None);
}

#[test]
fn preserves_exact_set_operations() {
    let a = interval(0, 10);
    let b = interval(3, 7);

    assert_eq!(a.intersection(b), Some(b));
    assert_eq!(a.union(b), vec![a]);

    assert_eq!(
        a.difference(b),
        vec![interval(0, 3), interval(7, 10)]
    );

    assert_eq!(b.difference(a), vec![]);

    let adjacent = interval(10, 15);

    assert_eq!(a.intersection(adjacent), None);
    assert_eq!(a.gap(adjacent), None);

    assert_eq!(
        a.union(adjacent),
        vec![interval(0, 15)]
    );

    let separated = interval(12, 15);

    assert_eq!(
        a.union(separated),
        vec![a, separated]
    );

    assert_eq!(
        a.gap(separated),
        Some(interval(10, 12))
    );

    assert_eq!(
        a.hull(separated),
        Some(interval(0, 15))
    );
}

#[test]
fn verifies_against_independent_membership_model() {
    use std::collections::BTreeSet;

    fn members(
        intervals: &[Interval],
    ) -> BTreeSet<i128> {
        let mut result = BTreeSet::new();

        for interval in intervals {
            result.extend(
                interval.start().coordinate()
                    ..interval.end().coordinate()
            );
        }

        result
    }

    let mut intervals = Vec::new();

    for start in -4..=4 {
        for end in start..=4 {
            intervals.push(interval(start, end));
        }
    }

    let mut comparisons = 0;

    for &a in &intervals {
        for &b in &intervals {
            let left = members(&[a]);
            let right = members(&[b]);

            let intersection: Vec<_> =
                a.intersection(b).into_iter().collect();

            assert_eq!(
                members(&intersection),
                left.intersection(&right)
                    .copied().collect()
            );

            assert_eq!(
                members(&a.union(b)),
                left.union(&right)
                    .copied().collect()
            );

            assert_eq!(
                members(&a.difference(b)),
                left.difference(&right)
                    .copied().collect()
            );

            assert_eq!(
                a.contains_interval(b),
                right.is_subset(&left)
            );

            assert_eq!(
                a.relation(b).map(|r| r.inverse()),
                b.relation(a)
            );

            comparisons += 5;
        }
    }

    assert_eq!(comparisons, 10_125);

    println!(
        "Independent membership comparisons: {comparisons}"
    );
}

#[test]
fn preserves_translation_and_splitting() {
    let original = interval(-10, 10);

    let shift = TemporalDelta::new(
        duration(50),
        false,
    );

    let translated = original.translated(shift).unwrap();

    assert_eq!(translated, interval(40, 60));

    assert_eq!(
        translated.duration(),
        original.duration()
    );

    assert_eq!(
        translated.translated(shift.reversed()),
        Ok(original)
    );

    let (left, right) =
        original.split_at(point(3)).unwrap();

    assert_eq!(left, interval(-10, 3));
    assert_eq!(right, interval(3, 10));

    assert_eq!(left.union(right), vec![original]);

    assert_eq!(
        left.duration().checked_add(right.duration()),
        Some(original.duration())
    );

    assert_eq!(
        original.split_at(point(11)),
        Err(IntervalError::OutsideInterval)
    );

    let (empty, remaining) =
        original.split_at(original.start()).unwrap();

    assert!(empty.is_empty());
    assert_eq!(remaining, original);

    let full = Interval::new(
        Instant::MIN,
        Instant::MAX,
    ).unwrap();

    assert_eq!(
        full.translated(shift),
        Err(IntervalError::OutsideDomain)
    );
}

#[test]
fn exercises_balanced_partitions_across_domain() {
    let mut count = 0;

    for length in 1u128..=128 {
        let original = Interval::from_start(
            Instant::MIN,
            duration(length),
        ).unwrap();

        for partitions in 1..=length {
            let mut boundary = original.start();
            let mut total = Duration::ZERO;

            for index in 0..partitions {
                let part = original
                    .partition_at(partitions, index)
                    .unwrap();

                assert_eq!(part.start(), boundary);

                let size = part.duration().outfloseconds();
                let quotient = length / partitions;
                let remainder = length % partitions;

                assert_eq!(
                    size,
                    quotient + u128::from(index < remainder)
                );

                total = total
                    .checked_add(part.duration())
                    .unwrap();

                boundary = part.end();
            }

            assert_eq!(boundary, original.end());
            assert_eq!(total, original.duration());

            count += 1;
        }
    }

    assert_eq!(count, 8_256);

    let full = Interval::new(
        Instant::MIN,
        Instant::MAX,
    ).unwrap();

    let count = u128::MAX;

    let first = full.partition_at(count, 0).unwrap();

    let last = full.partition_at(count, count - 1).unwrap();

    assert_eq!(first.start(), Instant::MIN);
    assert_eq!(last.end(), Instant::MAX);

    assert_eq!(first.duration(), duration(1));
    assert_eq!(last.duration(), duration(1));

    assert_eq!(
        full.partition_at(0, 0),
        Err(IntervalError::InvalidPartition)
    );

    assert_eq!(
        full.partition_at(count, count),
        Err(IntervalError::InvalidPartition)
    );

    println!("Balanced partition configurations: 8256");
    println!("Maximum partition capacity: {count}");
}

#[test]
fn composes_and_measures_live_temporal_intervals() {
    use std::time::{
        SystemTime,
        UNIX_EPOCH,
        Instant as MonotonicInstant,
    };

    use outflo::diagnostics::process_resources;

    use outflo::derivation::time::resolution::unix::
        resolve_unix_milliseconds;

    let previous =
        resolve_unix_milliseconds(1_796_188_239_724)
            .unwrap();

    let current_unix = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ).unwrap();

    let current =
        resolve_unix_milliseconds(current_unix).unwrap();

    let window = Interval::new(previous, current).unwrap();

    let before = process_resources();
    let start = MonotonicInstant::now();

    let mut boundary = window.start();
    let mut total = Duration::ZERO;

    for index in 0..10_000 {
        let part = window
            .partition_at(10_000, index)
            .unwrap();

        assert_eq!(part.start(), boundary);

        total = total
            .checked_add(part.duration())
            .unwrap();

        boundary = part.end();
    }

    let elapsed = start.elapsed();

    assert_eq!(boundary, window.end());
    assert_eq!(total, window.duration());

    println!("Window start: {}", window.start().coordinate());
    println!("Window end: {}", window.end().coordinate());
    println!("Exact duration: {}", total.outfloseconds());
    println!("Partitions: 10000");
    println!("Elapsed: {elapsed:?}");
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
    println!("Exact window recomposition: PASS");

    let representation = total
        .decompose_fixed(CONVENTIONAL_UNITS)
        .unwrap();

    assert_eq!(representation.recover(), Ok(total));

    println!("Mixed quantity representation: {representation:?}");
}
