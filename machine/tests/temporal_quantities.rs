use outflo::derivation::time::{
    Instant,
    quantum,
    quantity::*,
};

#[test]
fn preserves_full_unsigned_duration_domain() {
    let duration =
        Duration::between(Instant::MIN, Instant::MAX);

    assert_eq!(duration, Duration::MAX);

    let projection = duration.to_nanoseconds();

    assert_eq!(
        projection.whole(),
        870_989_759_999_999_999_999_999_999
    );

    assert_eq!(
        projection.fraction(),
        (
            170_141_183_460_033_736_851_687_303_715_884_105_728,
            170_141_183_460_469_231_731_687_303_715_884_105_728,
        )
    );

    assert_eq!(
        Duration::from_nanoseconds(
            projection,
            Rounding::Exact,
        ),
        Ok(Duration::MAX)
    );

    assert_eq!(
        duration.advance(Instant::MIN),
        Some(Instant::MAX)
    );

    assert_eq!(
        duration.retreat(Instant::MAX),
        Some(Instant::MIN)
    );

    assert!(
        Duration::MAX.checked_add(
            Duration::from_outfloseconds(1)
        ).is_none()
    );
}

#[test]
fn preserves_directed_temporal_relationships() {
    let forward =
        TemporalDelta::between(
            Instant::MIN,
            Instant::MAX,
        );

    assert_eq!(
        forward.direction(),
        Direction::Forward
    );

    assert_eq!(forward.magnitude(), Duration::MAX);

    assert_eq!(
        forward.apply(Instant::MIN),
        Some(Instant::MAX)
    );

    let backward = forward.reversed();

    assert_eq!(
        backward.direction(),
        Direction::Backward
    );

    assert_eq!(
        backward.apply(Instant::MAX),
        Some(Instant::MIN)
    );

    assert_eq!(
        backward.reversed(),
        forward
    );

    let zero = TemporalDelta::new(
        Duration::ZERO,
        true,
    );

    assert_eq!(zero.direction(), Direction::Zero);
    assert_eq!(zero.reversed(), zero);

    assert_eq!(
        zero.apply(Instant::MAX),
        Some(Instant::MAX)
    );

    assert!(forward.apply(Instant::MAX).is_none());

    let ten = Duration::from_outfloseconds(10);

    assert_eq!(
        ten.div_rem(3),
        Some((
            Duration::from_outfloseconds(3),
            Duration::from_outfloseconds(1),
        ))
    );

    assert_eq!(ten.div_rem(0), None);

    assert_eq!(
        ten.checked_mul(3),
        Some(Duration::from_outfloseconds(30))
    );
}

#[test]
fn requires_explicit_rounding_and_precision_policy() {
    let one_ns =
        ExactNanoseconds::new(1, 0).unwrap();

    assert_eq!(
        Duration::from_nanoseconds(
            one_ns,
            Rounding::Exact,
        ),
        Err(QuantityError::Inexact)
    );

    assert_eq!(
        Duration::from_nanoseconds(
            one_ns,
            Rounding::Floor,
        ),
        Ok(Duration::from_outfloseconds(
            390_684_692_918
        ))
    );

    assert_eq!(
        Duration::from_nanoseconds(
            one_ns,
            Rounding::Ceiling,
        ),
        Ok(Duration::from_outfloseconds(
            390_684_692_919
        ))
    );

    assert_eq!(
        Duration::from_nanoseconds(
            one_ns,
            Rounding::NearestTiesEven,
        ),
        Ok(Duration::from_outfloseconds(
            390_684_692_919
        ))
    );

    let one_quantum =
        Duration::from_outfloseconds(1)
            .to_nanoseconds();

    let numerator = one_quantum.fraction().0;

    let half =
        ExactNanoseconds::new(0, numerator / 2)
            .unwrap();

    assert_eq!(
        Duration::from_nanoseconds(
            half,
            Rounding::NearestTiesEven,
        ),
        Ok(Duration::ZERO)
    );

    let one_and_half =
        ExactNanoseconds::new(
            0,
            numerator + numerator / 2,
        ).unwrap();

    assert_eq!(
        Duration::from_nanoseconds(
            one_and_half,
            Rounding::NearestTiesEven,
        ),
        Ok(Duration::from_outfloseconds(2))
    );

    assert_eq!(
        ExactNanoseconds::new(0, quantum().1),
        Err(QuantityError::InvalidFraction)
    );

    let outside =
        ExactNanoseconds::new(
            870_989_760_000_000_000_000_000_000,
            0,
        ).unwrap();

    assert_eq!(
        Duration::from_nanoseconds(
            outside,
            Rounding::Floor,
        ),
        Err(QuantityError::OutsideDomain)
    );

    assert_eq!(
        one_quantum.rounded(Rounding::Exact),
        Err(QuantityError::Inexact)
    );

    assert_eq!(
        one_quantum.rounded(Rounding::Floor),
        Ok(0)
    );

    assert_eq!(
        one_quantum.rounded(Rounding::Ceiling),
        Ok(1)
    );
}

#[test]
fn preserves_fixed_unit_recomposition() {
    let units = [
        FixedUnit::Nanosecond,
        FixedUnit::Microsecond,
        FixedUnit::Millisecond,
        FixedUnit::Second,
        FixedUnit::Minute,
        FixedUnit::Hour,
        FixedUnit::FixedDay,
        FixedUnit::FixedWeek,
        FixedUnit::JulianYear,
    ];

    assert_eq!(
        FixedUnit::FixedDay.nanoseconds(),
        86_400_000_000_000
    );

    assert_eq!(
        FixedUnit::JulianYear.nanoseconds(),
        31_557_600_000_000_000
    );

    for unit in units {
        let size = unit.nanoseconds();

        for duration in [
            Duration::ZERO,
            Duration::from_outfloseconds(1),
            Duration::from_outfloseconds(1u128 << 127),
            Duration::MAX,
        ] {
            let projected =
                duration.project_unit(size).unwrap();

            assert_eq!(
                projected.recover(Rounding::Exact),
                Ok(duration)
            );
        }
    }

    assert_eq!(
        Duration::MAX.project_unit(0),
        Err(QuantityError::InvalidUnit)
    );

    assert_eq!(
        Duration::from_whole_units(
            u128::MAX,
            2,
            Rounding::Floor,
        ),
        Err(QuantityError::Overflow)
    );

    let projected =
        Duration::MAX.project_unit(
            FixedUnit::Second.nanoseconds()
        ).unwrap();

    assert_eq!(
        projected.whole_units,
        870_989_759_999_999_999
    );
}

#[test]
fn exercises_and_measures_full_domain_recovery() {
    use outflo::diagnostics::process_resources;
    use std::time::Instant as MonotonicInstant;

    // Reproducible full-width test inputs.
    let mut state: u128 =
        0x9e3779b97f4a7c15d1b54a32d192ed03;

    let before = process_resources();
    let start = MonotonicInstant::now();

    let count = 10_000;

    for _ in 0..count {
        state ^= state << 23;
        state ^= state >> 17;
        state ^= state << 26;

        let duration =
            Duration::from_outfloseconds(state);

        let projected = duration.to_nanoseconds();

        assert_eq!(
            Duration::from_nanoseconds(
                projected,
                Rounding::Exact,
            ),
            Ok(duration)
        );

        let projected =
            duration.project_unit(
                FixedUnit::Hour.nanoseconds()
            ).unwrap();

        assert_eq!(
            projected.recover(Rounding::Exact),
            Ok(duration)
        );
    }

    let elapsed = start.elapsed();
    let after = process_resources();

    println!("Full-domain cases: {count}");
    println!("Elapsed: {elapsed:?}");
    println!("Resources before: {before:?}");
    println!("Resources after: {after:?}");
}

#[test]
fn derives_quantity_from_real_observations() {
    use std::time::{SystemTime, UNIX_EPOCH};

    use outflo::derivation::time::resolution::unix::
        resolve_unix_milliseconds;

    // Previous persisted Human Time observation.
    let previous_unix = 1_796_188_239_724i64;

    // Newly captured observation.
    let current_unix = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ).unwrap();

    let previous =
        resolve_unix_milliseconds(previous_unix)
            .unwrap();

    let current =
        resolve_unix_milliseconds(current_unix)
            .unwrap();

    let delta =
        TemporalDelta::between(previous, current);

    assert_eq!(delta.apply(previous), Some(current));

    assert_eq!(
        delta.reversed().apply(current),
        Some(previous)
    );

    let magnitude = delta.magnitude();
    let exact = magnitude.to_nanoseconds();

    assert_eq!(
        Duration::from_nanoseconds(
            exact,
            Rounding::Exact,
        ),
        Ok(magnitude)
    );

    println!("Previous Unix: {previous_unix}");
    println!("Current Unix: {current_unix}");
    println!("Direction: {:?}", delta.direction());
    println!("Outfloseconds: {}", magnitude.outfloseconds());
    println!("Exact SI nanoseconds: {exact:?}");

    for unit in [
        FixedUnit::Second,
        FixedUnit::Minute,
        FixedUnit::Hour,
        FixedUnit::FixedDay,
    ] {
        let projected =
            magnitude.project_unit(unit.nanoseconds())
                .unwrap();

        assert_eq!(
            projected.recover(Rounding::Exact),
            Ok(magnitude)
        );

        println!("{unit:?}: {projected:?}");
    }
}
