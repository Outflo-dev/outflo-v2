// OUTFLŌ — THE MACHINE
// Owner: External rational temporal quantity resolution.
//
// External quantities:
//   unsigned 256-bit numerator
//   unsigned 256-bit denominator
//   independent direction
//   any supported SI unit
//
// Intermediate arithmetic:
//   unsigned 512-bit working capacity
//
// Canonical Duration remains unsigned 128-bit.
// Canonical Instant remains signed 128-bit.
//
// No floating-point arithmetic.

use std::cmp::Ordering;

use super::{
    Duration,
    Direction,
    TemporalDelta,
    QuantityError,
    Rounding,
    SiUnit,
    SiProjection,
    WideCount,
    rounding_increment,
};

use super::super::quantum;

/// Internal working integer.
/// Least significant limb first.
///
/// This is computational capacity, not canonical Time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Working([u64; 8]);

impl Working {
    const ZERO: Self = Self([0; 8]);

    fn from_wide(value: WideCount) -> Self {
        let limbs = value.limbs();

        Self([
            limbs[0],
            limbs[1],
            limbs[2],
            limbs[3],
            0, 0, 0, 0,
        ])
    }

    fn compare(self, other: Self) -> Ordering {
        self.0.iter().rev().cmp(
            other.0.iter().rev()
        )
    }

    fn checked_mul_small(
        self,
        multiplier: u64,
    ) -> Option<Self> {
        let mut result = [0u64; 8];
        let mut carry = 0u128;

        for (index, limb) in self.0.iter().enumerate() {
            let product =
                u128::from(*limb)
                    * u128::from(multiplier)
                    + carry;

            result[index] = product as u64;
            carry = product >> 64;
        }

        if carry != 0 {
            return None;
        }

        Some(Self(result))
    }

    fn checked_sub(self, other: Self) -> Option<Self> {
        let mut result = [0u64; 8];
        let mut borrow = false;

        for index in 0..8 {
            let (difference, first_borrow) =
                self.0[index]
                    .overflowing_sub(other.0[index]);

            let (difference, second_borrow) =
                difference.overflowing_sub(
                    u64::from(borrow)
                );

            result[index] = difference;

            borrow = first_borrow || second_borrow;
        }

        if borrow {
            return None;
        }

        Some(Self(result))
    }

    /// Exact binary long division.
    ///
    /// The quotient must fit the canonical duration
    /// domain. The remainder retains working capacity.
    fn divide_to_duration(
        self,
        denominator: Self,
    ) -> Result<(u128, Self), QuantityError> {
        if denominator == Self::ZERO {
            return Err(QuantityError::ZeroDenominator);
        }

        let mut quotient = 0u128;
        let mut remainder = Self::ZERO;

        for bit in (0usize..512).rev() {
            remainder = remainder
                .checked_mul_small(2)
                .ok_or(QuantityError::Overflow)?;

            let incoming =
                (self.0[bit / 64] >> (bit % 64)) & 1;

            remainder.0[0] |= incoming;

            if remainder.compare(denominator)
                != Ordering::Less
            {
                remainder = remainder
                    .checked_sub(denominator)
                    .ok_or(QuantityError::Overflow)?;

                if bit >= 128 {
                    return Err(QuantityError::OutsideDomain);
                }

                quotient |= 1u128 << bit;
            }
        }

        Ok((quotient, remainder))
    }
}

/// Exact externally supplied rational SI quantity.
///
/// Magnitude = numerator / denominator in the
/// selected SI unit.
///
/// Negative zero is normalized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RationalSiQuantity {
    numerator: WideCount,
    denominator: WideCount,
    unit: SiUnit,
    negative: bool,
}

impl RationalSiQuantity {
    pub fn new(
        numerator: WideCount,
        denominator: WideCount,
        unit: SiUnit,
        negative: bool,
    ) -> Result<Self, QuantityError> {
        if denominator == WideCount::ZERO {
            return Err(QuantityError::ZeroDenominator);
        }

        Ok(Self {
            numerator,
            denominator,
            unit,
            negative:
                negative && numerator != WideCount::ZERO,
        })
    }

    pub const fn fraction(self) -> (WideCount, WideCount) {
        (self.numerator, self.denominator)
    }

    pub const fn unit(self) -> SiUnit {
        self.unit
    }

    pub fn direction(self) -> Direction {
        if self.numerator == WideCount::ZERO {
            Direction::Zero
        } else if self.negative {
            Direction::Backward
        } else {
            Direction::Forward
        }
    }

    /// Resolve an external rational quantity into
    /// canonical Outfloseconds.
    ///
    /// Exact canonical magnitude:
    ///
    /// numerator * 2^127 * 10^max(exponent, 0)
    /// ---------------------------------------
    /// denominator * span * 10^max(-exponent, 0)
    ///
    /// Preserve the exact fractional residual.
    /// Reject quantities outside the canonical domain
    /// before applying any rounding policy.
    pub fn resolve(
        self,
        rounding: Rounding,
    ) -> Result<SiResolution, QuantityError> {
        let (span, capacity) = quantum();

        debug_assert!(capacity.is_power_of_two());

        let mut numerator =
            Working::from_wide(self.numerator);

        let mut denominator =
            Working::from_wide(self.denominator)
                .checked_mul_small(
                    u64::try_from(span)
                        .map_err(|_| QuantityError::Overflow)?
                )
                .ok_or(QuantityError::Overflow)?;

        // Multiply by the canonical power of two.
        // Consume the Clock definition, not a second
        // independently maintained temporal constant.
        for _ in 0..capacity.trailing_zeros() {
            numerator = numerator
                .checked_mul_small(2)
                .ok_or(QuantityError::Overflow)?;
        }

        let exponent = self.unit.exponent();

        if exponent >= 0 {
            for _ in 0..exponent as u32 {
                numerator = numerator
                    .checked_mul_small(10)
                    .ok_or(QuantityError::Overflow)?;
            }
        } else {
            for _ in 0..exponent.unsigned_abs() {
                denominator = denominator
                    .checked_mul_small(10)
                    .ok_or(QuantityError::Overflow)?;
            }
        }

        let (floor, remainder) =
            numerator.divide_to_duration(denominator)?;

        let inexact = remainder != Working::ZERO;

        if floor == u128::MAX && inexact {
            return Err(QuantityError::OutsideDomain);
        }

        let complement = denominator
            .checked_sub(remainder)
            .ok_or(QuantityError::Overflow)?;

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

        let increment = rounding_increment(
            inexact,
            remainder.compare(complement),
            floor % 2 != 0,
            magnitude_rounding,
        )?;

        let magnitude = floor
            .checked_add(u128::from(increment))
            .ok_or(QuantityError::OutsideDomain)?;

        Ok(SiResolution {
            source: self,

            delta: TemporalDelta::new(
                Duration::from_outfloseconds(magnitude),
                self.negative,
            ),

            floor_magnitude:
                Duration::from_outfloseconds(floor),

            remainder: remainder.0,
            denominator: denominator.0,
            rounding,
        })
    }
}

/// Result and exact numerical resolution evidence.
///
/// The residual describes a fraction of one
/// canonical Outflosecond above the magnitude floor.
///
/// Both residual arrays are least-significant
/// 64-bit limb first.
///
/// This evidence concerns mathematical rounding.
/// It does not establish the physical accuracy
/// or authenticity of the external observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiResolution {
    source: RationalSiQuantity,
    delta: TemporalDelta,
    floor_magnitude: Duration,
    remainder: [u64; 8],
    denominator: [u64; 8],
    rounding: Rounding,
}

impl SiResolution {
    pub const fn source(self) -> RationalSiQuantity {
        self.source
    }

    pub const fn delta(self) -> TemporalDelta {
        self.delta
    }

    pub const fn floor_magnitude(self) -> Duration {
        self.floor_magnitude
    }

    pub const fn residual(self) -> ([u64; 8], [u64; 8]) {
        (self.remainder, self.denominator)
    }

    pub const fn rounding(self) -> Rounding {
        self.rounding
    }

    pub fn is_exact(self) -> bool {
        self.remainder == [0; 8]
    }

    pub fn rounded_away_from_zero(self) -> bool {
        self.delta.magnitude() > self.floor_magnitude
    }

    /// Exact magnitude of the rounding error,
    /// expressed as a fraction of one Outflosecond.
    pub fn rounding_error(self) -> ([u64; 8], [u64; 8]) {
        if self.rounded_away_from_zero() {
            let complement = Working(self.denominator)
                .checked_sub(Working(self.remainder))
                .expect("valid resolution residual");

            (complement.0, self.denominator)
        } else {
            self.residual()
        }
    }
}

/// Exact signed SI representation.
///
/// Direction remains independent of the unsigned
/// SI magnitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedSiProjection {
    direction: Direction,
    magnitude: SiProjection,
}

impl SignedSiProjection {
    pub const fn direction(self) -> Direction {
        self.direction
    }

    pub const fn magnitude(self) -> SiProjection {
        self.magnitude
    }

    pub fn recover(self) -> Result<TemporalDelta, QuantityError> {
        Ok(TemporalDelta::new(
            self.magnitude.recover()?,
            self.direction == Direction::Backward,
        ))
    }
}

impl TemporalDelta {
    pub fn project_si(
        self,
        unit: SiUnit,
    ) -> Result<SignedSiProjection, QuantityError> {
        Ok(SignedSiProjection {
            direction: self.direction(),
            magnitude: self.magnitude().project_si(unit)?,
        })
    }
}
