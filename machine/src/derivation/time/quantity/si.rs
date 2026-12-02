// OUTFLŌ — THE MACHINE
// Owner: Exact SI temporal unit representation.
//
// Reference:
// https://www.bipm.org/en/measurement-units/si-prefixes
//
// All 24 decimal SI prefixes plus the second.
// No floating-point arithmetic.

use super::{
    Duration,
    ExactNanoseconds,
    QuantityError,
    Rounding,
    WideCount,
};

use super::super::{
    quantum,
    scale::multiply_divide,
};

#[repr(i8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SiUnit {
    Quectosecond = -30,
    Rontosecond = -27,
    Yoctosecond = -24,
    Zeptosecond = -21,
    Attosecond = -18,
    Femtosecond = -15,
    Picosecond = -12,
    Nanosecond = -9,
    Microsecond = -6,
    Millisecond = -3,
    Centisecond = -2,
    Decisecond = -1,
    Second = 0,
    Decasecond = 1,
    Hectosecond = 2,
    Kilosecond = 3,
    Megasecond = 6,
    Gigasecond = 9,
    Terasecond = 12,
    Petasecond = 15,
    Exasecond = 18,
    Zettasecond = 21,
    Yottasecond = 24,
    Ronnasecond = 27,
    Quettasecond = 30,
}

pub const SI_UNITS: &[SiUnit] = &[
    SiUnit::Quectosecond,
    SiUnit::Rontosecond,
    SiUnit::Yoctosecond,
    SiUnit::Zeptosecond,
    SiUnit::Attosecond,
    SiUnit::Femtosecond,
    SiUnit::Picosecond,
    SiUnit::Nanosecond,
    SiUnit::Microsecond,
    SiUnit::Millisecond,
    SiUnit::Centisecond,
    SiUnit::Decisecond,
    SiUnit::Second,
    SiUnit::Decasecond,
    SiUnit::Hectosecond,
    SiUnit::Kilosecond,
    SiUnit::Megasecond,
    SiUnit::Gigasecond,
    SiUnit::Terasecond,
    SiUnit::Petasecond,
    SiUnit::Exasecond,
    SiUnit::Zettasecond,
    SiUnit::Yottasecond,
    SiUnit::Ronnasecond,
    SiUnit::Quettasecond,
];

impl SiUnit {
    pub const fn exponent(self) -> i8 {
        self as i8
    }

    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Quectosecond => "qs",
            Self::Rontosecond => "rs",
            Self::Yoctosecond => "ys",
            Self::Zeptosecond => "zs",
            Self::Attosecond => "as",
            Self::Femtosecond => "fs",
            Self::Picosecond => "ps",
            Self::Nanosecond => "ns",
            Self::Microsecond => "µs",
            Self::Millisecond => "ms",
            Self::Centisecond => "cs",
            Self::Decisecond => "ds",
            Self::Second => "s",
            Self::Decasecond => "das",
            Self::Hectosecond => "hs",
            Self::Kilosecond => "ks",
            Self::Megasecond => "Ms",
            Self::Gigasecond => "Gs",
            Self::Terasecond => "Ts",
            Self::Petasecond => "Ps",
            Self::Exasecond => "Es",
            Self::Zettasecond => "Zs",
            Self::Yottasecond => "Ys",
            Self::Ronnasecond => "Rs",
            Self::Quettasecond => "Qs",
        }
    }
}

/// Exact quantity in the selected SI unit.
///
/// Value = whole + numerator / denominator.
///
/// No original canonical duration is embedded.
/// Recovery reconstructs the mathematical quantity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiProjection {
    unit: SiUnit,
    whole: WideCount,
    numerator: WideCount,
    denominator: WideCount,
}

impl SiProjection {
    pub const fn unit(self) -> SiUnit {
        self.unit
    }

    pub const fn whole(self) -> WideCount {
        self.whole
    }

    pub const fn fraction(
        self,
    ) -> (WideCount, WideCount) {
        (self.numerator, self.denominator)
    }

    pub fn recover(self) -> Result<Duration, QuantityError> {
        let (_, denominator) = quantum();
        let exponent = self.unit.exponent();

        let (seconds, fraction) = if exponent < 0 {
            let mut whole = self.whole;

            let mut fraction = self.numerator
                .to_u128()
                .ok_or(QuantityError::InvalidFraction)?;

            // Reverse decimal expansion without
            // overflowing native integer capacity.

            for _ in 0..exponent.unsigned_abs() {
                let (quotient, digit) =
                    whole.div_rem_small(10)
                        .ok_or(QuantityError::InvalidUnit)?;

                let digit = u128::from(digit);

                let tail =
                    digit * (denominator % 10)
                    + fraction % 10;

                if tail % 10 != 0 {
                    return Err(QuantityError::Inexact);
                }

                fraction =
                    digit * (denominator / 10)
                    + fraction / 10
                    + tail / 10;

                whole = quotient;
            }

            (
                whole.to_u128()
                    .ok_or(QuantityError::OutsideDomain)?,
                fraction,
            )
        } else {
            let factor = 10u128.pow(exponent as u32);

            let (extra_seconds, fraction) =
                unpack_fraction(
                    self.numerator,
                    denominator,
                );

            let whole = self.whole
                .to_u128()
                .ok_or(QuantityError::OutsideDomain)?;

            let seconds = whole
                .checked_mul(factor)
                .and_then(|value| {
                    value.checked_add(extra_seconds)
                })
                .ok_or(QuantityError::Overflow)?;

            (seconds, fraction)
        };

        let (additional_ns, numerator) =
            multiply_divide(
                fraction,
                1_000_000_000,
                denominator,
            ).ok_or(QuantityError::Overflow)?;

        let whole_ns = seconds
            .checked_mul(1_000_000_000)
            .and_then(|value| {
                value.checked_add(additional_ns)
            })
            .ok_or(QuantityError::Overflow)?;

        Duration::from_nanoseconds(
            ExactNanoseconds::new(whole_ns, numerator)?,
            Rounding::Exact,
        )
    }
}

/// Pack whole * denominator + fraction.
///
/// The denominator is inherited from the Clock
/// and is an exact power of two.
fn pack_fraction(
    whole: u128,
    fraction: u128,
    denominator: u128,
) -> WideCount {
    let shift = denominator.trailing_zeros();

    debug_assert!(denominator.is_power_of_two());
    debug_assert!(shift > 0);
    debug_assert!(fraction < denominator);

    WideCount::from_halves(
        whole >> (128 - shift),
        (whole << shift) | fraction,
    )
}

fn unpack_fraction(
    value: WideCount,
    denominator: u128,
) -> (u128, u128) {
    let shift = denominator.trailing_zeros();
    let (high, low) = value.halves();

    (
        (high << (128 - shift)) | (low >> shift),
        low & (denominator - 1),
    )
}

impl Duration {
    pub fn project_si(
        self,
        unit: SiUnit,
    ) -> Result<SiProjection, QuantityError> {
        let (span_seconds, denominator) = quantum();

        let (whole_seconds, fraction) =
            multiply_divide(
                self.outfloseconds(),
                span_seconds,
                denominator,
            ).ok_or(QuantityError::Overflow)?;

        let exponent = unit.exponent();

        if exponent < 0 {
            let mut whole =
                WideCount::from_u128(whole_seconds);

            let mut remainder = fraction;

            // Exact decimal long scaling.
            // Never materialize the oversized product.

            for _ in 0..exponent.unsigned_abs() {
                let (digit, next_remainder) =
                    multiply_divide(
                        remainder,
                        10,
                        denominator,
                    ).ok_or(QuantityError::Overflow)?;

                whole = whole
                    .checked_mul_add_small(
                        10,
                        digit as u64,
                    )
                    .ok_or(QuantityError::Overflow)?;

                remainder = next_remainder;
            }

            Ok(SiProjection {
                unit,
                whole,
                numerator:
                    WideCount::from_u128(remainder),
                denominator:
                    WideCount::from_u128(denominator),
            })
        } else {
            let factor = 10u128.pow(exponent as u32);

            Ok(SiProjection {
                unit,

                whole: WideCount::from_u128(
                    whole_seconds / factor
                ),

                numerator: pack_fraction(
                    whole_seconds % factor,
                    fraction,
                    denominator,
                ),

                denominator: pack_fraction(
                    factor,
                    0,
                    denominator,
                ),
            })
        }
    }
}
