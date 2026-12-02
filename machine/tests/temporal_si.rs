use outflo::derivation::time::{
    Instant,
    quantity::*,
};

#[test]
fn preserves_wide_numerical_capacity() {
    assert_eq!(WideCount::ZERO.bit_length(), 0);
    assert_eq!(WideCount::MAX.bit_length(), 256);

    assert_eq!(
        WideCount::MAX.to_string(),
        concat!(
            "115792089237316195423570985008687907853",
            "269984665640564039457584007913129639935"
        )
    );

    let native_max =
        WideCount::from_u128(u128::MAX);

    assert_eq!(
        native_max.to_u128(),
        Some(u128::MAX)
    );

    let extended = native_max
        .checked_mul_add_small(1, 1)
        .unwrap();

    assert_eq!(extended.bit_length(), 129);
    assert_eq!(extended.to_u128(), None);
    assert_eq!(extended.limbs(), [0, 0, 1, 0]);

    assert!(
        WideCount::MAX
            .checked_mul_add_small(1, 1)
            .is_none()
    );

    assert!(
        WideCount::MAX
            .checked_mul_add_small(2, 0)
            .is_none()
    );

    let (quotient, remainder) =
        WideCount::MAX.div_rem_small(10).unwrap();

    assert_eq!(
        quotient.checked_mul_add_small(10, remainder),
        Some(WideCount::MAX)
    );

    assert_eq!(
        WideCount::MAX.div_rem_small(0),
        None
    );
}

#[test]
fn covers_every_official_si_prefix() {
    let expected = [
        -30, -27, -24, -21, -18, -15, -12,
        -9, -6, -3, -2, -1, 0, 1, 2, 3,
        6, 9, 12, 15, 18, 21, 24, 27, 30,
    ];

    assert_eq!(SI_UNITS.len(), 25);

    let mut symbols =
        std::collections::HashSet::new();

    for (&unit, exponent) in
        SI_UNITS.iter().zip(expected)
    {
        assert_eq!(unit.exponent(), exponent);
        assert!(symbols.insert(unit.symbol()));
    }
}

#[test]
fn preserves_independent_extreme_references() {
    let maximum = Duration::MAX;

    let quecto = maximum
        .project_si(SiUnit::Quectosecond)
        .unwrap();

    assert_eq!(
        quecto.whole().to_string(),
        "870989759999999999999999999999999999997440391143"
    );

    assert_eq!(quecto.whole().bit_length(), 160);

    assert_eq!(
        quecto.fraction().0.to_string(),
        "125878954916412270145625968606913232896"
    );

    assert_eq!(
        quecto.fraction().1.to_string(),
        "170141183460469231731687303715884105728"
    );

    assert_eq!(quecto.recover(), Ok(maximum));

    let quetta = maximum
        .project_si(SiUnit::Quettasecond)
        .unwrap();

    assert_eq!(quetta.whole(), WideCount::ZERO);

    assert_eq!(
        quetta.fraction().0.to_string(),
        "148191228548350065633366709058545005435409850400000000000"
    );

    assert_eq!(
        quetta.fraction().1.to_string(),
        concat!(
            "170141183460469231731687303715884105728",
            "0000000000",
            "0000000000",
            "0000000000"
        )
    );

    assert_eq!(
        quetta.fraction().1.bit_length(),
        227
    );

    assert_eq!(quetta.recover(), Ok(maximum));
}

#[test]
fn preserves_entire_domain_in_all_units() {
    let quantities = [
        Duration::ZERO,
        Duration::from_outfloseconds(1),
        Duration::from_outfloseconds(u64::MAX as u128),
        Duration::from_outfloseconds(1u128 << 127),
        Duration::MAX,
    ];

    for quantity in quantities {
        for &unit in SI_UNITS {
            let projected =
                quantity.project_si(unit).unwrap();

            assert_eq!(
                projected.recover(),
                Ok(quantity),
                "{unit:?}"
            );
        }
    }
}

#[test]
fn agrees_with_existing_nanosecond_owner() {
    for quantity in [
        Duration::ZERO,
        Duration::from_outfloseconds(1),
        Duration::from_outfloseconds(1u128 << 127),
        Duration::MAX,
    ] {
        let previous = quantity.to_nanoseconds();

        let si = quantity
            .project_si(SiUnit::Nanosecond)
            .unwrap();

        assert_eq!(
            si.whole().to_u128(),
            Some(previous.whole())
        );

        assert_eq!(
            si.fraction().0.to_u128(),
            Some(previous.fraction().0)
        );

        assert_eq!(
            si.fraction().1.to_u128(),
            Some(previous.fraction().1)
        );
    }
}

#[test]
fn exercises_and_measures_all_si_units() {
    use outflo::diagnostics::process_resources;
    use std::time::Instant as MonotonicInstant;

    let mut state =
        0x9e3779b97f4a7c15d1b54a32d192ed03u128;

    let before = process_resources();
    let start = MonotonicInstant::now();

    let mut count = 0;

    for _ in 0..400 {
        state ^= state << 23;
        state ^= state >> 17;
        state ^= state << 26;

        let quantity =
            Duration::from_outfloseconds(state);

        for &unit in SI_UNITS {
            let representation =
                quantity.project_si(unit).unwrap();

            assert_eq!(
                representation.recover(),
                Ok(quantity)
            );

            count += 1;
        }
    }

    assert_eq!(count, 10_000);

    println!("SI recovery cases: {count}");
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
}

#[test]
fn expresses_real_temporal_relationship_in_all_units() {
    use std::time::{SystemTime, UNIX_EPOCH};

    use outflo::derivation::time::resolution::unix::
        resolve_unix_milliseconds;

    let previous = resolve_unix_milliseconds(
        1_796_188_239_724
    ).unwrap();

    let current_unix = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ).unwrap();

    let current =
        resolve_unix_milliseconds(current_unix).unwrap();

    let duration = Duration::between(previous, current);

    println!("Previous: {}", previous.coordinate());
    println!("Current: {}", current.coordinate());
    println!("Duration: {}", duration.outfloseconds());

    for &unit in SI_UNITS {
        let representation =
            duration.project_si(unit).unwrap();

        let (numerator, denominator) =
            representation.fraction();

        println!(
            "{} + {}/{} {}",
            representation.whole(),
            numerator,
            denominator,
            unit.symbol(),
        );

        assert_eq!(
            representation.recover(),
            Ok(duration)
        );
    }

    assert_eq!(
        Duration::between(Instant::MIN, Instant::MAX),
        Duration::MAX
    );

    println!("All SI representations recover exactly.");
}
