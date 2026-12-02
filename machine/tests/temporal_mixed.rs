use outflo::derivation::time::{
    Instant,
    quantity::*,
};

fn zero() -> ExactNanoseconds {
    ExactNanoseconds::new(0, 0).unwrap()
}

#[test]
fn preserves_maximum_duration_decomposition() {
    let representation = Duration::MAX
        .decompose_fixed(CONVENTIONAL_UNITS)
        .unwrap();

    let counts: Vec<u128> = representation
        .components()
        .iter()
        .map(|component| component.count)
        .collect();

    // Independent arbitrary-precision reference.
    assert_eq!(
        counts,
        [
            1_440_128_571_428,
            3,
            23,
            59,
            59,
            999,
            999,
            999,
        ]
    );

    assert_eq!(representation.remainder().whole(), 0);

    assert_eq!(
        representation.remainder().fraction(),
        (
            170_141_183_460_033_736_851_687_303_715_884_105_728,
            170_141_183_460_469_231_731_687_303_715_884_105_728,
        )
    );

    assert_eq!(
        representation.recover(),
        Ok(Duration::MAX)
    );
}

#[test]
fn accommodates_arbitrary_unit_selection() {
    let quantities = [
        Duration::ZERO,
        Duration::from_outfloseconds(1),
        Duration::from_outfloseconds(1u128 << 127),
        Duration::MAX,
    ];

    let selections: &[&[u128]] = &[
        &[],
        &[1],
        &[1000, 7, 3],
        &[100000, 100, 9, 1],
        &[u128::MAX, 1000, 1],
    ];

    for quantity in quantities {
        for &selection in selections {
            let representation =
                quantity.decompose(selection).unwrap();

            assert_eq!(
                representation.recover(),
                Ok(quantity)
            );

            if let Some(&last) = selection.last() {
                assert!(
                    representation.remainder().whole() < last
                );
            }
        }
    }

    for invalid in [
        &[0][..],
        &[5, 5],
        &[1, 2],
        &[10, 0],
    ] {
        assert_eq!(
            Duration::MAX.decompose(invalid),
            Err(QuantityError::InvalidUnit)
        );
    }
}

#[test]
fn sums_external_components_before_rounding() {
    let counts = [1, 2, 3, 4, 5, 6, 7, 8];

    let components: Vec<FixedComponent> =
        CONVENTIONAL_UNITS.iter()
            .zip(counts)
            .map(|(&unit, count)| {
                FixedComponent::new(unit, count)
            })
            .collect();

    let expected_nanoseconds =
        788_645_006_007_008u128;

    let floor = Duration::from_fixed_components(
        &components,
        zero(),
        Rounding::Floor,
    ).unwrap();

    assert_eq!(
        floor.outfloseconds(),
        308_111_531_993_719_897_316_686_920
    );

    assert_eq!(
        Duration::from_fixed_components(
            &components,
            zero(),
            Rounding::Floor,
        ),
        Duration::from_nanoseconds(
            ExactNanoseconds::new(
                expected_nanoseconds,
                0,
            ).unwrap(),
            Rounding::Floor,
        )
    );

    let nearest = Duration::from_fixed_components(
        &components,
        zero(),
        Rounding::NearestTiesEven,
    ).unwrap();

    assert_eq!(nearest, floor);

    assert_eq!(
        Duration::from_fixed_components(
            &components,
            zero(),
            Rounding::Exact,
        ),
        Err(QuantityError::Inexact)
    );

    let mut reordered = components.clone();
    reordered.reverse();

    assert_eq!(
        Duration::from_fixed_components(
            &reordered,
            zero(),
            Rounding::Floor,
        ),
        Ok(floor)
    );

    let repeated = [
        FixedComponent::new(FixedUnit::Second, 1),
        FixedComponent::new(FixedUnit::Second, 2),
    ];

    assert_eq!(
        Duration::from_fixed_components(
            &repeated,
            zero(),
            Rounding::NearestTiesEven,
        ),
        Duration::from_whole_units(
            3,
            FixedUnit::Second.nanoseconds(),
            Rounding::NearestTiesEven,
        )
    );
}

#[test]
fn preserves_signed_mixed_relationships() {
    let forward = TemporalDelta::between(
        Instant::MIN,
        Instant::MAX,
    );

    for delta in [
        forward,
        forward.reversed(),
        TemporalDelta::between(
            Instant::ZERO,
            Instant::ZERO,
        ),
    ] {
        let representation = delta
            .decompose_fixed(CONVENTIONAL_UNITS)
            .unwrap();

        assert_eq!(
            representation.direction(),
            delta.direction()
        );

        assert_eq!(
            representation.recover(),
            Ok(delta)
        );
    }

    let components = [
        FixedComponent::new(FixedUnit::Nanosecond, 1),
    ];

    let positive_ceiling = Duration::from_fixed_components(
        &components,
        zero(),
        Rounding::Ceiling,
    ).unwrap();

    let negative_floor = TemporalDelta::from_fixed_components(
        &components,
        zero(),
        true,
        Rounding::Floor,
    ).unwrap();

    assert_eq!(
        negative_floor,
        TemporalDelta::new(positive_ceiling, true)
    );
}

#[test]
fn rejects_invalid_and_overflowing_composition() {
    let invalid = [FixedComponent {
        nanoseconds_per_unit: 0,
        count: 0,
    }];

    assert_eq!(
        Duration::from_fixed_components(
            &invalid,
            zero(),
            Rounding::Floor,
        ),
        Err(QuantityError::InvalidUnit)
    );

    let overflowing = [FixedComponent {
        nanoseconds_per_unit: u128::MAX,
        count: 2,
    }];

    assert_eq!(
        Duration::from_fixed_components(
            &overflowing,
            zero(),
            Rounding::Floor,
        ),
        Err(QuantityError::Overflow)
    );

    let outside = [FixedComponent::new(
        FixedUnit::Second,
        870_989_760_000_000_000,
    )];

    assert_eq!(
        Duration::from_fixed_components(
            &outside,
            zero(),
            Rounding::Floor,
        ),
        Err(QuantityError::OutsideDomain)
    );
}

#[test]
fn exercises_and_measures_full_domain_decomposition() {
    use outflo::diagnostics::process_resources;
    use std::time::Instant as MonotonicInstant;

    let mut state =
        0x9e3779b97f4a7c15d1b54a32d192ed03u128;

    let before = process_resources();
    let start = MonotonicInstant::now();

    for _ in 0..10_000 {
        state ^= state << 23;
        state ^= state >> 17;
        state ^= state << 26;

        let quantity =
            Duration::from_outfloseconds(state);

        let representation = quantity
            .decompose_fixed(CONVENTIONAL_UNITS)
            .unwrap();

        assert_eq!(
            representation.recover(),
            Ok(quantity)
        );
    }

    println!("Mixed quantity cases: 10000");
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
}

#[test]
fn decomposes_and_recovers_live_temporal_relationship() {
    use std::time::{SystemTime, UNIX_EPOCH};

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

    let delta = TemporalDelta::between(previous, current);

    let representation = delta
        .decompose_fixed(CONVENTIONAL_UNITS)
        .unwrap();

    println!("Previous: {}", previous.coordinate());
    println!("Current: {}", current.coordinate());
    println!("Direction: {:?}", representation.direction());

    for (&unit, component) in CONVENTIONAL_UNITS
        .iter()
        .zip(representation.magnitude().components())
    {
        println!("{unit:?}: {}", component.count);
    }

    println!(
        "Exact remaining quantity: {:?}",
        representation.magnitude().remainder()
    );

    let recovered = representation.recover().unwrap();

    assert_eq!(recovered, delta);
    assert_eq!(recovered.apply(previous), Some(current));

    println!("Exact canonical recomposition: PASS");
}
