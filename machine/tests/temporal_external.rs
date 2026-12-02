use outflo::derivation::time::{
    Instant,
    quantity::*,
};

fn wide(text: &str) -> WideCount {
    text.parse().unwrap()
}

fn native(value: u128) -> WideCount {
    WideCount::from_u128(value)
}

fn source(
    numerator: u128,
    denominator: u128,
    unit: SiUnit,
    negative: bool,
) -> RationalSiQuantity {
    RationalSiQuantity::new(
        native(numerator),
        native(denominator),
        unit,
        negative,
    ).unwrap()
}

#[test]
fn accepts_full_wide_decimal_domain() {
    let maximum = WideCount::MAX.to_string();

    assert_eq!(
        maximum.parse::<WideCount>(),
        Ok(WideCount::MAX)
    );

    assert_eq!(wide("000000"), WideCount::ZERO);
    assert_eq!(wide("123456789"), native(123456789));

    assert_eq!(
        format!("{maximum}0").parse::<WideCount>(),
        Err(QuantityError::Overflow)
    );

    for invalid in ["", "-1", "+1", "1.5", "1e3", " 1"] {
        assert_eq!(
            invalid.parse::<WideCount>(),
            Err(QuantityError::InvalidNumber)
        );
    }
}

#[test]
fn resolves_equivalent_external_units() {
    let expected = source(
        1, 1, SiUnit::Second, false
    ).resolve(Rounding::NearestTiesEven).unwrap();

    for &unit in SI_UNITS {
        let exponent = unit.exponent();

        let (numerator, denominator) = if exponent < 0 {
            (10u128.pow(exponent.unsigned_abs() as u32), 1)
        } else {
            (1, 10u128.pow(exponent as u32))
        };

        let resolved = source(
            numerator,
            denominator,
            unit,
            false,
        ).resolve(Rounding::NearestTiesEven).unwrap();

        assert_eq!(
            resolved.delta(),
            expected.delta(),
            "{unit:?}"
        );
    }

    assert_eq!(
        expected.delta().magnitude().outfloseconds(),
        390_684_692_918_707_176_837
    );

    assert!(!expected.is_exact());
}

#[test]
fn preserves_full_domain_external_extremes() {
    // Independently reduced rational expressions
    // of Duration::MAX in the extreme SI units.

    let cases = [
        (
            SiUnit::Quectosecond,
            "8423696075871593258930642438062079999975244982124422676861286163330078125",
            "9671406556917033397649408",
        ),
        (
            SiUnit::Quettasecond,
            "185239035685437582041708386323181256794262313",
            "212676479325586539664609129644855132160000000000000000000",
        ),
        (
            SiUnit::Second,
            "9044874789328006935630292300936584804407339501953125",
            "10384593717069655257060992658440192",
        ),
    ];

    for (unit, numerator, denominator) in cases {
        for negative in [false, true] {
            let input = RationalSiQuantity::new(
                wide(numerator),
                wide(denominator),
                unit,
                negative,
            ).unwrap();

            let result = input.resolve(Rounding::Exact).unwrap();

            assert!(result.is_exact());

            assert_eq!(
                result.delta().magnitude(),
                Duration::MAX
            );

            let (start, end) = if negative {
                (Instant::MAX, Instant::MIN)
            } else {
                (Instant::MIN, Instant::MAX)
            };

            assert_eq!(
                result.delta().apply(start),
                Some(end)
            );

            assert_eq!(
                result.rounding_error().0,
                [0; 8]
            );
        }
    }
}

#[test]
fn retains_exact_rounding_evidence() {
    let input = source(
        1, 1, SiUnit::Nanosecond, false
    );

    assert_eq!(
        input.resolve(Rounding::Exact),
        Err(QuantityError::Inexact)
    );

    let floor = input.resolve(Rounding::Floor).unwrap();

    let ceiling = input.resolve(Rounding::Ceiling).unwrap();

    let nearest = input
        .resolve(Rounding::NearestTiesEven)
        .unwrap();

    assert_eq!(
        floor.delta().magnitude().outfloseconds(),
        390_684_692_918
    );

    assert_eq!(
        ceiling.delta().magnitude().outfloseconds(),
        390_684_692_919
    );

    assert_eq!(nearest.delta(), ceiling.delta());

    assert!(!floor.rounded_away_from_zero());
    assert!(ceiling.rounded_away_from_zero());

    let (remainder, denominator) = floor.residual();

    let narrow = |limbs: [u64; 8]| {
        assert_eq!(limbs[2..], [0; 6]);

        limbs[0] as u128
            | ((limbs[1] as u128) << 64)
    };

    // Independent integer arithmetic fixtures.
    assert_eq!(
        narrow(remainder),
        307_971_891_687_303_715_884_105_728
    );

    assert_eq!(
        narrow(denominator),
        435_494_880_000_000_000_000_000_000
    );

    assert_eq!(
        narrow(ceiling.rounding_error().0),
        narrow(denominator) - narrow(remainder)
    );

    let negative = source(
        1, 1, SiUnit::Nanosecond, true
    );

    assert_eq!(
        negative.resolve(Rounding::Floor).unwrap().delta(),
        ceiling.delta().reversed()
    );

    assert_eq!(
        negative.resolve(Rounding::Ceiling).unwrap().delta(),
        floor.delta().reversed()
    );
}

#[test]
fn rounds_exact_halfway_relationships() {
    let denominator = wide(
        "340282366920938463463374607431768211456"
    );

    let span = 435_494_880_000_000_000u128;

    for (multiplier, expected) in [(1, 0), (3, 2), (5, 2), (7, 4)] {
        for negative in [false, true] {
            let input = RationalSiQuantity::new(
                native(span * multiplier),
                denominator,
                SiUnit::Second,
                negative,
            ).unwrap();

            let result = input
                .resolve(Rounding::NearestTiesEven)
                .unwrap();

            assert_eq!(
                result.delta(),
                TemporalDelta::new(
                    Duration::from_outfloseconds(expected),
                    negative,
                )
            );
        }
    }
}

#[test]
fn rejects_invalid_and_outside_quantities() {
    assert_eq!(
        RationalSiQuantity::new(
            native(1),
            WideCount::ZERO,
            SiUnit::Second,
            false,
        ),
        Err(QuantityError::ZeroDenominator)
    );

    let zero = source(
        0, 1, SiUnit::Quettasecond, true
    );

    assert_eq!(zero.direction(), Direction::Zero);

    assert!(
        zero.resolve(Rounding::Exact)
            .unwrap().is_exact()
    );

    let outside = source(
        870_989_760_000_000_000,
        1,
        SiUnit::Second,
        false,
    );

    for rounding in [
        Rounding::Exact,
        Rounding::Floor,
        Rounding::Ceiling,
        Rounding::NearestTiesEven,
    ] {
        assert_eq!(
            outside.resolve(rounding),
            Err(QuantityError::OutsideDomain)
        );
    }

    let wide_equal = RationalSiQuantity::new(
        WideCount::MAX,
        WideCount::MAX,
        SiUnit::Second,
        false,
    ).unwrap();

    assert_eq!(
        wide_equal.resolve(Rounding::Floor)
            .unwrap().delta(),

        source(1, 1, SiUnit::Second, false)
            .resolve(Rounding::Floor)
            .unwrap().delta()
    );

    let wide_outside = RationalSiQuantity::new(
        WideCount::MAX,
        native(1),
        SiUnit::Quettasecond,
        false,
    ).unwrap();

    assert_eq!(
        wide_outside.resolve(Rounding::Floor),
        Err(QuantityError::OutsideDomain)
    );
}

#[test]
fn preserves_signed_si_representations() {
    let deltas = [
        TemporalDelta::between(Instant::MIN, Instant::MAX),
        TemporalDelta::between(Instant::MAX, Instant::MIN),
        TemporalDelta::between(Instant::ZERO, Instant::ZERO),
    ];

    for delta in deltas {
        for &unit in SI_UNITS {
            let representation = delta.project_si(unit).unwrap();

            assert_eq!(
                representation.direction(),
                delta.direction()
            );

            assert_eq!(
                representation.recover(),
                Ok(delta)
            );
        }
    }
}

#[test]
fn exercises_and_measures_external_resolution() {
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

        let numerator = state;

        // A rational quantity equal to the original
        // canonical duration, expressed in SI seconds.
        //
        // Cross the native 128-bit multiplication
        // boundary when constructing the external input.

        let external_numerator = native(numerator)
            .checked_mul_add_small(
                435_494_880_000_000_000,
                0,
            ).unwrap();

        let input = RationalSiQuantity::new(
            external_numerator,
            native(1u128 << 127),
            SiUnit::Second,
            false,
        ).unwrap();

        let result = input.resolve(Rounding::Exact).unwrap();

        assert!(result.is_exact());

        assert_eq!(
            result.delta().magnitude().outfloseconds(),
            numerator
        );
    }

    println!("External rational cases: 10000");
    println!("Elapsed: {:?}", start.elapsed());
    println!("Resources before: {before:?}");
    println!("Resources after: {:?}", process_resources());
}

#[test]
fn applies_external_quantity_to_live_time() {
    use std::time::{SystemTime, UNIX_EPOCH};

    use outflo::derivation::time::resolution::unix::
        resolve_unix_milliseconds;

    let now_unix = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ).unwrap();

    let now = resolve_unix_milliseconds(now_unix).unwrap();

    // External duration: one third of an SI second.
    let input = source(
        1, 3, SiUnit::Second, false
    );

    let resolution = input
        .resolve(Rounding::NearestTiesEven)
        .unwrap();

    let later = resolution.delta().apply(now).unwrap();

    assert_eq!(
        resolution.delta().reversed().apply(later),
        Some(now)
    );

    assert_eq!(
        TemporalDelta::between(now, later),
        resolution.delta()
    );

    println!("Live coordinate: {}", now.coordinate());
    println!("Derived coordinate: {}", later.coordinate());
    println!("External quantity: {input:?}");
    println!("Resolution: {resolution:?}");
    println!("Exact rounding error: {:?}", resolution.rounding_error());
    println!("Canonical recomposition: PASS");
}
