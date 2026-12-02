use outflo::derivation::time::{
    Instant,
    quantity::*,
};

fn d(value: u128) -> Duration {
    Duration::from_outfloseconds(value)
}

fn ratio(a: u128, b: u128) -> DurationRatio {
    DurationRatio::new(a, b).unwrap()
}

#[test]
fn preserves_exact_reduced_ratios() {
    assert_eq!(ratio(12, 18), ratio(2, 3));

    assert_eq!(
        d(12).ratio_to(d(18)),
        Ok(ratio(2, 3))
    );

    assert_eq!(
        ratio(0, u128::MAX),
        DurationRatio::ZERO
    );

    assert_eq!(
        DurationRatio::new(1, 0),
        Err(QuantityError::ZeroDenominator)
    );

    assert_eq!(
        Duration::ZERO.ratio_to(Duration::ZERO),
        Err(QuantityError::ZeroDenominator)
    );

    assert_eq!(
        DurationRatio::ZERO.reciprocal(),
        Err(QuantityError::ZeroDenominator)
    );

    let large = ratio(u128::MAX, u128::MAX - 1);

    assert_eq!(
        large.checked_mul(large.reciprocal().unwrap()),
        Ok(DurationRatio::ONE)
    );

    assert_eq!(
        ratio(u128::MAX, 1).checked_mul(ratio(2, 1)),
        Err(QuantityError::Overflow)
    );
}

#[test]
fn scales_without_intermediate_overflow() {
    let max = u128::MAX;

    assert_eq!(
        Duration::MAX.scaled_by(
            ratio(max - 1, max),
            Rounding::Exact,
        ),
        Ok(d(max - 1))
    );

    // Independent arbitrary-precision reference.
    assert_eq!(
        Duration::MAX.scaled_by(
            ratio(2, 3),
            Rounding::Exact,
        ),
        Ok(d(
            226_854_911_280_625_642_308_916_404_954_512_140_970
        ))
    );

    // Exact quotient: MAX - 17.
    // Exact remainder: 40.
    assert_eq!(
        d(max - 7).scaled_by(
            ratio(max - 13, max - 3),
            Rounding::Floor,
        ),
        Ok(d(max - 17))
    );

    assert_eq!(
        d(max - 7).scaled_by(
            ratio(max - 13, max - 3),
            Rounding::Ceiling,
        ),
        Ok(d(max - 16))
    );

    assert_eq!(
        Duration::MAX.scaled_by(
            ratio(max, max - 1),
            Rounding::Floor,
        ),
        Err(QuantityError::Overflow)
    );

    assert_eq!(
        Duration::MAX.scaled_by(
            DurationRatio::ZERO,
            Rounding::Exact,
        ),
        Ok(Duration::ZERO)
    );
}

#[test]
fn preserves_rounding_semantics() {
    let half = ratio(1, 2);

    assert_eq!(
        d(5).scaled_by(half, Rounding::Exact),
        Err(QuantityError::Inexact)
    );

    assert_eq!(
        d(5).scaled_by(half, Rounding::Floor),
        Ok(d(2))
    );

    assert_eq!(
        d(5).scaled_by(half, Rounding::Ceiling),
        Ok(d(3))
    );

    assert_eq!(
        d(5).scaled_by(half, Rounding::NearestTiesEven),
        Ok(d(2))
    );

    assert_eq!(
        d(7).scaled_by(half, Rounding::NearestTiesEven),
        Ok(d(4))
    );

    let negative = TemporalDelta::new(d(5), true);

    assert_eq!(
        negative.scaled_by(half, Rounding::Floor),
        Ok(TemporalDelta::new(d(3), true))
    );

    assert_eq!(
        negative.scaled_by(half, Rounding::Ceiling),
        Ok(TemporalDelta::new(d(2), true))
    );

    assert_eq!(
        negative.scaled_by(half, Rounding::NearestTiesEven),
        Ok(TemporalDelta::new(d(2), true))
    );

    assert_eq!(
        Duration::MAX.scaled_by(
            half,
            Rounding::NearestTiesEven,
        ),
        Ok(d(1u128 << 127))
    );
}

#[test]
fn composes_directed_quantities() {
    let forward =
        TemporalDelta::between(Instant::MIN, Instant::MAX);

    let backward = forward.reversed();

    let zero = TemporalDelta::new(Duration::ZERO, false);

    assert_eq!(forward.checked_add(backward), Some(zero));
    assert_eq!(backward.checked_add(forward), Some(zero));
    assert_eq!(forward.checked_sub(forward), Some(zero));

    assert!(forward.checked_add(forward).is_none());
    assert!(backward.checked_add(backward).is_none());

    let first = TemporalDelta::new(d(17), false);
    let second = TemporalDelta::new(d(21), true);

    assert_eq!(
        first.checked_add(second),
        Some(TemporalDelta::new(d(4), true))
    );

    assert_eq!(
        second.checked_add(first),
        first.checked_add(second)
    );

    let start = Instant::from_coordinate(100);

    let sequential = second.apply(
        first.apply(start).unwrap()
    );

    let composed =
        first.checked_add(second).unwrap().apply(start);

    assert_eq!(sequential, composed);
}

#[test]
fn exercises_and_measures_full_domain_ratios() {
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

        let denominator = state.max(1);
        let numerator = denominator / 3;

        assert_eq!(
            d(denominator).scaled_by(
                ratio(numerator, denominator),
                Rounding::Exact,
            ),
            Ok(d(numerator))
        );
    }

    println!("Full-domain ratio cases: 10000");
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
}

#[test]
fn composes_a_real_temporal_relationship() {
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

    let total = TemporalDelta::between(previous, current);

    let first = total.scaled_by(
        ratio(1, 3),
        Rounding::NearestTiesEven,
    ).unwrap();

    let remaining = total.checked_sub(first).unwrap();

    let intermediate = first.apply(previous).unwrap();

    assert_eq!(
        remaining.apply(intermediate),
        Some(current)
    );

    assert_eq!(
        first.checked_add(remaining),
        Some(total)
    );

    println!("Previous: {}", previous.coordinate());
    println!("Current: {}", current.coordinate());
    println!("Intermediate: {}", intermediate.coordinate());
    println!("Total: {total:?}");
    println!("First portion: {first:?}");
    println!("Remaining portion: {remaining:?}");
    println!("Exact recomposition: PASS");
}
