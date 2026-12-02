// OUTFLŌ — THE MACHINE
// Owner: Canonical temporal quantities.
//
// Instant is a coordinate.
// Duration is an unsigned quantity.
// TemporalDelta is a directed relationship.
//
// Calendar periods are not fixed durations.
// All canonical calculations use integers.

use super::{
    Instant,
    quantum,
    resolve_si_nanoseconds,
};

use super::scale::{
    nanosecond_scale,
    project_magnitude,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityError {
    InvalidNumber,
    ZeroDenominator,
    InvalidFraction,
    InvalidUnit,
    OutsideDomain,
    Inexact,
    Overflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Exact,
    Floor,
    Ceiling,
    NearestTiesEven,
}

/// Exact nonnegative SI-nanosecond quantity.
///
/// Value = whole + numerator / denominator.
///
/// The denominator is inherited from the Clock.
/// The fractional numerator is always less than
/// that denominator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactNanoseconds {
    whole: u128,
    numerator: u128,
}

impl ExactNanoseconds {
    pub fn new(
        whole: u128,
        numerator: u128,
    ) -> Result<Self, QuantityError> {
        if numerator >= quantum().1 {
            return Err(QuantityError::InvalidFraction);
        }

        Ok(Self {
            whole,
            numerator,
        })
    }

    pub const fn whole(self) -> u128 {
        self.whole
    }

    pub fn fraction(self) -> (u128, u128) {
        (self.numerator, quantum().1)
    }

    pub const fn is_integral(self) -> bool {
        self.numerator == 0
    }

    pub fn rounded(
        self,
        rounding: Rounding,
    ) -> Result<u128, QuantityError> {
        let denominator = quantum().1;

        round_unsigned(
            self.whole,
            self.numerator,
            denominator,
            rounding,
        )
    }
}

/// Exact unsigned number of Outfloseconds.
///
/// The full distance between Instant::MIN and
/// Instant::MAX is representable.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq,
    PartialOrd, Ord, Hash, Default,
)]
pub struct Duration(u128);

impl Duration {
    pub const ZERO: Self = Self(0);
    pub const MAX: Self = Self(u128::MAX);

    pub const fn from_outfloseconds(
        quantity: u128,
    ) -> Self {
        Self(quantity)
    }

    pub const fn outfloseconds(self) -> u128 {
        self.0
    }

    pub fn between(
        first: Instant,
        second: Instant,
    ) -> Self {
        Self(first.distance(second))
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }

    pub fn checked_mul(self, multiplier: u128) -> Option<Self> {
        self.0.checked_mul(multiplier).map(Self)
    }

    /// Exact quotient and remaining canonical quantity.
    pub fn div_rem(
        self,
        divisor: u128,
    ) -> Option<(Self, Self)> {
        if divisor == 0 {
            return None;
        }

        Some((
            Self(self.0 / divisor),
            Self(self.0 % divisor),
        ))
    }

    pub fn advance(self, instant: Instant) -> Option<Instant> {
        instant.advance(self.0)
    }

    pub fn retreat(self, instant: Instant) -> Option<Instant> {
        instant.retreat(self.0)
    }

    pub fn to_nanoseconds(self) -> ExactNanoseconds {
        let (whole, numerator) =
            project_magnitude(self.0);

        ExactNanoseconds {
            whole,
            numerator,
        }
    }

    /// Resolve an exact rational SI-nanosecond quantity
    /// into canonical Duration.
    ///
    /// Reuses the existing Clock's integer resolution.
    /// The fractional residual is resolved without
    /// introducing a second large-integer algorithm.
    ///
    /// Inputs outside the duration domain are rejected
    /// even when a rounded value might fit.
    pub fn from_nanoseconds(
        value: ExactNanoseconds,
        rounding: Rounding,
    ) -> Result<Self, QuantityError> {
        let (span_ns, denominator) =
            nanosecond_scale();

        if value.whole >= span_ns * 2 {
            return Err(QuantityError::OutsideDomain);
        }

        // Resolve the integer part in the existing
        // Clock domain. A duration may cover both halves.
        let blocks = value.whole / span_ns;
        let remaining = value.whole % span_ns;

        let coordinate =
            resolve_si_nanoseconds(remaining as i128)
                .ok_or(QuantityError::OutsideDomain)?;

        let base = blocks * denominator
            + coordinate.coordinate() as u128;

        let (base_whole, base_fraction) =
            project_magnitude(base);

        // Exact remaining SI-nanosecond numerator.
        let residual = if value.whole == base_whole {
            value.numerator - base_fraction
        } else {
            debug_assert_eq!(
                value.whole - base_whole,
                1
            );

            denominator - base_fraction
                + value.numerator
        };

        let additional = residual / span_ns;
        let remainder = residual % span_ns;

        let floor = base.checked_add(additional)
            .ok_or(QuantityError::OutsideDomain)?;

        if floor == u128::MAX && remainder != 0 {
            return Err(QuantityError::OutsideDomain);
        }

        round_unsigned(
            floor,
            remainder,
            span_ns,
            rounding,
        ).map(Self).map_err(|error| {
            if error == QuantityError::Overflow {
                QuantityError::OutsideDomain
            } else {
                error
            }
        })
    }

    /// Project into any positive whole-nanosecond unit.
    ///
    /// The remaining quantity is preserved exactly
    /// in SI nanoseconds, including its fraction.
    pub fn project_unit(
        self,
        nanoseconds_per_unit: u128,
    ) -> Result<UnitProjection, QuantityError> {
        if nanoseconds_per_unit == 0 {
            return Err(QuantityError::InvalidUnit);
        }

        let value = self.to_nanoseconds();

        Ok(UnitProjection {
            whole_units:
                value.whole / nanoseconds_per_unit,

            remaining_nanoseconds: ExactNanoseconds {
                whole: value.whole % nanoseconds_per_unit,
                numerator: value.numerator,
            },

            nanoseconds_per_unit,
        })
    }

    pub fn from_whole_units(
        count: u128,
        nanoseconds_per_unit: u128,
        rounding: Rounding,
    ) -> Result<Self, QuantityError> {
        if nanoseconds_per_unit == 0 {
            return Err(QuantityError::InvalidUnit);
        }

        let whole = count
            .checked_mul(nanoseconds_per_unit)
            .ok_or(QuantityError::Overflow)?;

        Self::from_nanoseconds(
            ExactNanoseconds::new(whole, 0)?,
            rounding,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitProjection {
    pub whole_units: u128,
    pub remaining_nanoseconds: ExactNanoseconds,
    pub nanoseconds_per_unit: u128,
}

impl UnitProjection {
    pub fn recover(
        self,
        rounding: Rounding,
    ) -> Result<Duration, QuantityError> {
        if self.nanoseconds_per_unit == 0
            || self.remaining_nanoseconds.whole
                >= self.nanoseconds_per_unit
        {
            return Err(QuantityError::InvalidUnit);
        }

        let whole = self.whole_units
            .checked_mul(self.nanoseconds_per_unit)
            .and_then(|value| {
                value.checked_add(
                    self.remaining_nanoseconds.whole
                )
            })
            .ok_or(QuantityError::Overflow)?;

        Duration::from_nanoseconds(
            ExactNanoseconds::new(
                whole,
                self.remaining_nanoseconds.numerator,
            )?,
            rounding,
        )
    }
}

/// Conventional fixed-duration units.
///
/// FixedDay and FixedWeek are SI-duration conventions,
/// not civil calendar periods.
///
/// JulianYear = exactly 365.25 fixed days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedUnit {
    Nanosecond,
    Microsecond,
    Millisecond,
    Second,
    Minute,
    Hour,
    FixedDay,
    FixedWeek,
    JulianYear,
}

impl FixedUnit {
    pub const fn nanoseconds(self) -> u128 {
        const SECOND: u128 = 1_000_000_000;
        const MINUTE: u128 = 60 * SECOND;
        const HOUR: u128 = 60 * MINUTE;
        const DAY: u128 = 24 * HOUR;

        match self {
            Self::Nanosecond => 1,
            Self::Microsecond => 1_000,
            Self::Millisecond => 1_000_000,
            Self::Second => SECOND,
            Self::Minute => MINUTE,
            Self::Hour => HOUR,
            Self::FixedDay => DAY,
            Self::FixedWeek => 7 * DAY,
            Self::JulianYear => 365 * DAY + 6 * HOUR,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Backward,
    Zero,
    Forward,
}

/// Signed temporal relationship without a signed
/// magnitude overflow or a negative-zero state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemporalDelta {
    magnitude: Duration,
    negative: bool,
}

impl TemporalDelta {
    pub fn new(
        magnitude: Duration,
        negative: bool,
    ) -> Self {
        Self {
            magnitude,
            negative:
                negative && magnitude != Duration::ZERO,
        }
    }

    pub fn between(
        from: Instant,
        to: Instant,
    ) -> Self {
        Self::new(
            Duration::between(from, to),
            to < from,
        )
    }

    pub const fn magnitude(self) -> Duration {
        self.magnitude
    }

    pub fn direction(self) -> Direction {
        if self.magnitude == Duration::ZERO {
            Direction::Zero
        } else if self.negative {
            Direction::Backward
        } else {
            Direction::Forward
        }
    }

    pub fn reversed(self) -> Self {
        Self::new(
            self.magnitude,
            !self.negative,
        )
    }

    pub fn apply(self, instant: Instant) -> Option<Instant> {
        if self.negative {
            self.magnitude.retreat(instant)
        } else {
            self.magnitude.advance(instant)
        }
    }
}

/// Shared unsigned rounding policy.
/// The exact fractional relationship is supplied
/// as remainder / denominator.

mod ratio;

pub use ratio::DurationRatio;

mod wide;
mod si;

pub use wide::WideCount;

pub use si::{
    SiUnit,
    SiProjection,
    SI_UNITS,
};

/// One rounding decision for narrow and wide quantities.
fn rounding_increment(
    inexact: bool,
    half: std::cmp::Ordering,
    odd: bool,
    rounding: Rounding,
) -> Result<bool, QuantityError> {
    use std::cmp::Ordering;

    match rounding {
        Rounding::Exact => {
            if inexact {
                Err(QuantityError::Inexact)
            } else {
                Ok(false)
            }
        }

        Rounding::Floor => Ok(false),

        Rounding::Ceiling => Ok(inexact),

        Rounding::NearestTiesEven => Ok(
            half == Ordering::Greater
                || (half == Ordering::Equal && odd)
        ),
    }
}

fn round_unsigned(
    whole: u128,
    remainder: u128,
    denominator: u128,
    rounding: Rounding,
) -> Result<u128, QuantityError> {
    debug_assert!(denominator != 0);
    debug_assert!(remainder < denominator);

    let increment = rounding_increment(
        remainder != 0,
        remainder.cmp(&(denominator - remainder)),
        whole % 2 != 0,
        rounding,
    )?;

    whole.checked_add(u128::from(increment))
        .ok_or(QuantityError::Overflow)
}

mod external;

pub use external::{
    RationalSiQuantity,
    SiResolution,
    SignedSiProjection,
};

mod mixed;

pub use mixed::{
    FixedComponent,
    MixedDuration,
    SignedMixedDuration,
    CONVENTIONAL_UNITS,
};
