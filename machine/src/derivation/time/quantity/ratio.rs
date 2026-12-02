// OUTFLŌ — THE MACHINE
// Owner: Temporal quantity ratios and composition.
//
// Ratios are dimensionless.
// Ratios preserve exact integer relationships.
// Directed quantities preserve direction separately
// from their unsigned magnitude.

use super::{
    Duration,
    TemporalDelta,
    QuantityError,
    Rounding,
    round_unsigned,
};

use super::super::scale::multiply_divide;

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let remainder = a % b;

        a = b;
        b = remainder;
    }

    a
}

/// Exact reduced nonnegative rational relationship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DurationRatio {
    numerator: u128,
    denominator: u128,
}

impl DurationRatio {
    pub const ZERO: Self = Self {
        numerator: 0,
        denominator: 1,
    };

    pub const ONE: Self = Self {
        numerator: 1,
        denominator: 1,
    };

    pub fn new(
        numerator: u128,
        denominator: u128,
    ) -> Result<Self, QuantityError> {
        if denominator == 0 {
            return Err(QuantityError::ZeroDenominator);
        }

        let divisor = gcd(numerator, denominator);

        Ok(Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        })
    }

    pub const fn numerator(self) -> u128 {
        self.numerator
    }

    pub const fn denominator(self) -> u128 {
        self.denominator
    }

    pub fn reciprocal(self) -> Result<Self, QuantityError> {
        Self::new(self.denominator, self.numerator)
    }

    /// Compose ratios with cross-cancellation before
    /// multiplication, preserving representable results.
    pub fn checked_mul(
        self,
        other: Self,
    ) -> Result<Self, QuantityError> {
        let first =
            gcd(self.numerator, other.denominator);

        let second =
            gcd(other.numerator, self.denominator);

        let numerator = (self.numerator / first)
            .checked_mul(other.numerator / second)
            .ok_or(QuantityError::Overflow)?;

        let denominator = (self.denominator / second)
            .checked_mul(other.denominator / first)
            .ok_or(QuantityError::Overflow)?;

        Self::new(numerator, denominator)
    }
}

impl Duration {
    /// Exact relationship between two durations.
    pub fn ratio_to(
        self,
        other: Self,
    ) -> Result<DurationRatio, QuantityError> {
        DurationRatio::new(
            self.outfloseconds(),
            other.outfloseconds(),
        )
    }

    /// Scale by a rational quantity without requiring
    /// the intermediate product to fit in 128 bits.
    pub fn scaled_by(
        self,
        ratio: DurationRatio,
        rounding: Rounding,
    ) -> Result<Self, QuantityError> {
        let (whole, remainder) = multiply_divide(
            self.outfloseconds(),
            ratio.numerator,
            ratio.denominator,
        ).ok_or(QuantityError::Overflow)?;

        round_unsigned(
            whole,
            remainder,
            ratio.denominator,
            rounding,
        ).map(Self::from_outfloseconds)
    }
}

impl TemporalDelta {
    /// Add directed quantities without converting
    /// either magnitude into a signed integer.
    pub fn checked_add(
        self,
        other: Self,
    ) -> Option<Self> {
        if self.negative == other.negative {
            return Some(Self::new(
                self.magnitude.checked_add(other.magnitude)?,
                self.negative,
            ));
        }

        if self.magnitude >= other.magnitude {
            Some(Self::new(
                self.magnitude.checked_sub(other.magnitude)?,
                self.negative,
            ))
        } else {
            Some(Self::new(
                other.magnitude.checked_sub(self.magnitude)?,
                other.negative,
            ))
        }
    }

    pub fn checked_sub(
        self,
        other: Self,
    ) -> Option<Self> {
        self.checked_add(other.reversed())
    }

    /// Mathematical rounding applies to the directed
    /// result, not merely its unsigned magnitude.
    pub fn scaled_by(
        self,
        ratio: DurationRatio,
        rounding: Rounding,
    ) -> Result<Self, QuantityError> {
        let magnitude_rounding = match (
            self.negative,
            rounding,
        ) {
            (true, Rounding::Floor) =>
                Rounding::Ceiling,

            (true, Rounding::Ceiling) =>
                Rounding::Floor,

            (_, policy) => policy,
        };

        Ok(Self::new(
            self.magnitude.scaled_by(
                ratio,
                magnitude_rounding,
            )?,
            self.negative,
        ))
    }
}
