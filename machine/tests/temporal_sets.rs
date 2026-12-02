use std::ops::Bound::*;

use outflo::derivation::time::{
    Instant,
    interval::*,
    quantity::*,
};

fn p(value: i128) -> Instant {
    Instant::from_coordinate(value)
}

fn span(first: i128, last: i128) -> CoordinateSpan {
    CoordinateSpan::new(p(first), p(last)).unwrap()
}

fn set(spans: &[(i128, i128)]) -> CoordinateSet {
    CoordinateSet::new(
        spans.iter()
            .map(|&(a, b)| span(a, b))
            .collect()
    )
}

#[test]
fn preserves_every_boundary_kind() {
    let cases = [
        (Included(p(0)), Included(p(4)), span(0, 4)),
        (Included(p(0)), Excluded(p(4)), span(0, 3)),
        (Excluded(p(0)), Included(p(4)), span(1, 4)),
        (Excluded(p(0)), Excluded(p(4)), span(1, 3)),
    ];

    for (lower, upper, expected) in cases {
        assert_eq!(
            CoordinateSpan::from_bounds(lower, upper),
            Ok(Some(expected))
        );
    }

    assert_eq!(
        CoordinateSpan::from_bounds(
            Included(p(5)),
            Included(p(5)),
        ),
        Ok(Some(span(5, 5)))
    );

    assert_eq!(
        CoordinateSpan::from_bounds(
            Excluded(p(5)),
            Included(p(5)),
        ),
        Ok(None)
    );

    assert_eq!(
        CoordinateSpan::from_bounds(
            Excluded(p(5)),
            Excluded(p(6)),
        ),
        Ok(None)
    );

    assert_eq!(
        CoordinateSpan::from_bounds(
            Excluded(Instant::MAX),
            Unbounded,
        ),
        Ok(None)
    );

    assert_eq!(
        CoordinateSpan::from_bounds(
            Unbounded,
            Excluded(Instant::MIN),
        ),
        Ok(None)
    );

    assert_eq!(
        CoordinateSpan::from_bounds(
            Included(p(6)),
            Included(p(5)),
        ),
        Err(IntervalError::ReversedBoundaries)
    );
}

#[test]
fn preserves_full_domain_cardinality() {
    let full = CoordinateSet::full();

    assert!(full.contains(Instant::MIN));
    assert!(full.contains(Instant::ZERO));
    assert!(full.contains(Instant::MAX));

    assert_eq!(
        full.cardinality().to_string(),
        "340282366920938463463374607431768211456"
    );

    assert_eq!(full.cardinality().bit_length(), 129);

    assert_eq!(
        CoordinateSpan::from_bounds(Unbounded, Unbounded),
        Ok(Some(full.spans()[0]))
    );

    let without_zero = full.difference(&set(&[(0, 0)]));

    assert_eq!(
        without_zero.cardinality().to_u128(),
        Some(u128::MAX)
    );

    assert!(!without_zero.contains(Instant::ZERO));

    assert_eq!(
        without_zero.complement(),
        set(&[(0, 0)])
    );

    let boundary_interval = Interval::new(
        Instant::MIN,
        Instant::MAX,
    ).unwrap();

    let membership =
        CoordinateSet::from_intervals(&[boundary_interval]);

    assert_eq!(
        membership.cardinality().to_u128(),
        Some(u128::MAX)
    );

    assert_eq!(
        boundary_interval.duration(),
        Duration::MAX
    );

    assert!(!membership.contains(Instant::MAX));
    assert!(full.contains(Instant::MAX));
}

#[test]
fn normalizes_overlapping_and_adjacent_spans() {
    let original = set(&[
        (20, 30),
        (0, 5),
        (6, 10),
        (3, 8),
        (11, 19),
        (40, 50),
        (40, 50),
    ]);

    assert_eq!(
        original.spans(),
        &[span(0, 30), span(40, 50)]
    );

    assert_eq!(
        original.cardinality().to_u128(),
        Some(42)
    );

    assert!(!original.contains(p(31)));
    assert!(!original.contains(p(39)));
    assert!(original.contains(p(40)));
}

#[test]
fn verifies_all_membership_set_operations() {
    let collections: Vec<_> = (0u16..128)
        .map(|mask| {
            let spans = (0..7)
                .filter(|&index| mask & (1 << index) != 0)
                .map(|index| {
                    let coordinate = index as i128 - 3;

                    span(coordinate, coordinate)
                })
                .collect();

            CoordinateSet::new(spans)
        })
        .collect();

    let mask_of = |value: &CoordinateSet| -> u16 {
        let mut mask = 0u16;

        for index in 0..7 {
            if value.contains(p(index as i128 - 3)) {
                mask |= 1 << index;
            }
        }

        mask
    };

    let mut comparisons = 0;

    for (a_mask, a) in collections.iter().enumerate() {
        for (b_mask, b) in collections.iter().enumerate() {
            let a_mask = a_mask as u16;
            let b_mask = b_mask as u16;

            assert_eq!(
                mask_of(&a.union(b)),
                a_mask | b_mask
            );

            assert_eq!(
                mask_of(&a.intersection(b)),
                a_mask & b_mask
            );

            assert_eq!(
                mask_of(&a.difference(b)),
                a_mask & !b_mask
            );

            assert_eq!(
                mask_of(&a.symmetric_difference(b)),
                a_mask ^ b_mask
            );

            assert_eq!(
                a.is_subset(b),
                a_mask & !b_mask == 0
            );

            assert_eq!(
                a.is_disjoint(b),
                a_mask & b_mask == 0
            );

            comparisons += 6;
        }
    }

    assert_eq!(comparisons, 98_304);

    println!("Membership comparisons: {comparisons}");
}

#[test]
fn preserves_set_translation_and_complement() {
    let original = set(&[(-10, 10), (20, 30)]);

    let delta = TemporalDelta::new(
        Duration::from_outfloseconds(100),
        false,
    );

    let translated = original.translated(delta).unwrap();

    assert_eq!(
        translated,
        set(&[(90, 110), (120, 130)])
    );

    assert_eq!(
        translated.translated(delta.reversed()),
        Ok(original.clone())
    );

    assert_eq!(
        translated.cardinality(),
        original.cardinality()
    );

    assert_eq!(
        original.complement().complement(),
        original
    );

    assert_eq!(
        original.union(&original.complement()),
        CoordinateSet::full()
    );

    assert!(
        original.intersection(&original.complement())
            .is_empty()
    );

    assert_eq!(
        CoordinateSet::full().translated(delta),
        Err(IntervalError::OutsideDomain)
    );
}

#[test]
fn preserves_basic_relation_compositions() {
    use IntervalRelation::*;

    assert_eq!(
        Before.compose(Before),
        RelationSet::singleton(Before)
    );

    assert_eq!(
        Meets.compose(Meets),
        RelationSet::singleton(Before)
    );

    assert_eq!(
        Overlaps.compose(Overlaps),
        RelationSet::from_relations(&[
            Before,
            Meets,
            Overlaps,
        ])
    );

    assert_eq!(
        During.compose(Contains),
        RelationSet::ALL
    );

    assert_eq!(RelationSet::ALL.len(), 13);

    for relation in ALL_RELATIONS {
        let single = RelationSet::singleton(relation);

        assert_eq!(relation.compose(Equals), single);
        assert_eq!(Equals.compose(relation), single);

        assert_eq!(
            single.inverse().inverse(),
            single
        );

        assert_eq!(
            single.complement().len(),
            12
        );

        assert_eq!(
            single.compose(RelationSet::EMPTY),
            RelationSet::EMPTY
        );

        assert_eq!(
            single.union(single.complement()),
            RelationSet::ALL
        );
    }
}

#[test]
fn verifies_every_relation_composition_pair() {
    // Independent larger endpoint domain.
    // Production composition uses six ranks.
    // This test enumerates eight.

    let mut intervals = Vec::new();

    for start in 0..8 {
        for end in start + 1..8 {
            intervals.push(
                Interval::new(p(start), p(end)).unwrap()
            );
        }
    }

    let index = |relation| {
        ALL_RELATIONS.iter()
            .position(|&value| value == relation)
            .unwrap()
    };

    let mut expected = [[RelationSet::EMPTY; 13]; 13];

    for &a in &intervals {
        for &b in &intervals {
            for &c in &intervals {
                let ab = a.relation(b).unwrap();
                let bc = b.relation(c).unwrap();
                let ac = a.relation(c).unwrap();

                let entry =
                    &mut expected[index(ab)][index(bc)];

                *entry = entry.union(
                    RelationSet::singleton(ac)
                );
            }
        }
    }

    for a in ALL_RELATIONS {
        for b in ALL_RELATIONS {
            assert_eq!(
                a.compose(b),
                expected[index(a)][index(b)]
            );

            assert_eq!(
                a.compose(b).inverse(),
                b.inverse().compose(a.inverse())
            );

            assert!(!a.compose(b).is_empty());
        }
    }

    println!("Basic composition pairs: 169");
    println!("Eight-rank interval triples: 21952");
}

#[test]
fn preserves_relation_algebra_associativity() {
    let mut count = 0;

    for a in ALL_RELATIONS {
        for b in ALL_RELATIONS {
            for c in ALL_RELATIONS {
                let a = RelationSet::singleton(a);
                let b = RelationSet::singleton(b);
                let c = RelationSet::singleton(c);

                assert_eq!(
                    a.compose(b).compose(c),
                    a.compose(b.compose(c))
                );

                count += 1;
            }
        }
    }

    assert_eq!(count, 2197);

    println!("Associativity cases: {count}");
}

#[test]
fn composes_live_window_membership() {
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

    let unix_now = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ).unwrap();

    let current =
        resolve_unix_milliseconds(unix_now).unwrap();

    let window = Interval::new(previous, current).unwrap();

    let before = process_resources();
    let start = MonotonicInstant::now();

    let partitions: Vec<_> = (0..10_000)
        .map(|index| {
            window.partition_at(10_000, index).unwrap()
        })
        .collect();

    let normalized =
        CoordinateSet::from_intervals(&partitions);

    assert_eq!(
        normalized,
        CoordinateSet::from_intervals(&[window])
    );

    assert_eq!(normalized.spans().len(), 1);

    assert_eq!(
        normalized.cardinality().to_u128(),
        Some(window.duration().outfloseconds())
    );

    let closed = CoordinateSet::new(vec![
        CoordinateSpan::new(previous, current).unwrap()
    ]);

    assert_eq!(
        closed.difference(&normalized),
        CoordinateSet::new(vec![
            CoordinateSpan::new(current, current).unwrap()
        ])
    );

    println!("Window start: {}", previous.coordinate());
    println!("Window end: {}", current.coordinate());
    println!("Input intervals: {}", partitions.len());
    println!("Normalized spans: {}", normalized.spans().len());
    println!("Cardinality: {}", normalized.cardinality());
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
    println!("Exact membership recomposition: PASS");
}
