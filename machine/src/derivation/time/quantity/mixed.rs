// OUTFLŌ — THE MACHINE
// Owner: Fixed temporal quantity decomposition
// and recomposition.
//
// Units are positive whole SI nanoseconds.
// Calendar-relative quantities remain separate.
//
// Decomposition preserves every fractional remainder.
// External components are summed before rounding.

use super::{
    Duration,
    TemporalDelta,
    Direction,
    ExactNanoseconds,
    FixedUnit,
    QuantityError,
    Rounding,
};

pub const CONVENTIONAL_UNITS: &[FixedUnit] = &[
    FixedUnit::FixedWeek,
    FixedUnit::FixedDay,
    FixedUnit::Hour,
    FixedUnit::Minute,
    FixedUnit::Second,
    FixedUnit::Millisecond,
    FixedUnit::Microsecond,
    FixedUnit::Nanosecond,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedComponent {
    pub nanoseconds_per_unit: u128,
    pub count: u128,
}

impl FixedComponent {
    pub const fn new(
        unit: FixedUnit,
        count: u128,
    ) -> Self {
        Self {
            nanoseconds_per_unit: unit.nanoseconds(),
            count,
        }
    }
}

/// Exact greedy decomposition into selected units.
///
/// Contains no original canonical duration.
/// Recomposition must recover it mathematically.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixedDuration {
    components: Vec<FixedComponent>,
    remainder: ExactNanoseconds,
}

impl MixedDuration {
    pub fn components(&self) -> &[FixedComponent] {
        &self.components
    }

    pub const fn remainder(&self) -> ExactNanoseconds {
        self.remainder
    }

    pub fn recover(&self) -> Result<Duration, QuantityError> {
        Duration::from_fixed_components(
            &self.components,
            self.remainder,
            Rounding::Exact,
        )
    }
}

/// Exact signed mixed-unit representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedMixedDuration {
    direction: Direction,
    magnitude: MixedDuration,
}

impl SignedMixedDuration {
    pub const fn direction(&self) -> Direction {
        self.direction
    }

    pub fn magnitude(&self) -> &MixedDuration {
        &self.magnitude
    }

    pub fn recover(&self) -> Result<TemporalDelta, QuantityError> {
        Ok(TemporalDelta::new(
            self.magnitude.recover()?,
            self.direction == Direction::Backward,
        ))
    }
}

impl Duration {
    /// Decompose into strictly descending positive units.
    ///
    /// Units need not divide each other exactly.
    /// An empty selection preserves the complete
    /// quantity as the remainder.
    pub fn decompose(
        self,
        units: &[u128],
    ) -> Result<MixedDuration, QuantityError> {
        if units.contains(&0)
            || units.windows(2).any(|pair| {
                pair[0] <= pair[1]
            })
        {
            return Err(QuantityError::InvalidUnit);
        }

        let exact = self.to_nanoseconds();

        let mut whole = exact.whole();

        let mut components = Vec::with_capacity(units.len());

        for &unit in units {
            components.push(FixedComponent {
                nanoseconds_per_unit: unit,
                count: whole / unit,
            });

            whole %= unit;
        }

        Ok(MixedDuration {
            components,

            remainder: ExactNanoseconds::new(
                whole,
                exact.fraction().0,
            )?,
        })
    }

    pub fn decompose_fixed(
        self,
        units: &[FixedUnit],
    ) -> Result<MixedDuration, QuantityError> {
        let sizes: Vec<u128> = units.iter()
            .map(|unit| unit.nanoseconds())
            .collect();

        self.decompose(&sizes)
    }

    /// Compose externally supplied fixed components.
    ///
    /// Repeated units and arbitrary input order are valid.
    /// No intermediate rounding of individual components.
    pub fn from_fixed_components(
        components: &[FixedComponent],
        remainder: ExactNanoseconds,
        rounding: Rounding,
    ) -> Result<Self, QuantityError> {
        let mut whole = remainder.whole();

        for component in components {
            if component.nanoseconds_per_unit == 0 {
                return Err(QuantityError::InvalidUnit);
            }

            let contribution = component.count
                .checked_mul(component.nanoseconds_per_unit)
                .ok_or(QuantityError::Overflow)?;

            whole = whole
                .checked_add(contribution)
                .ok_or(QuantityError::Overflow)?;
        }

        Self::from_nanoseconds(
            ExactNanoseconds::new(
                whole,
                remainder.fraction().0,
            )?,
            rounding,
        )
    }
}

impl TemporalDelta {
    pub fn decompose(
        self,
        units: &[u128],
    ) -> Result<SignedMixedDuration, QuantityError> {
        Ok(SignedMixedDuration {
            direction: self.direction(),
            magnitude: self.magnitude().decompose(units)?,
        })
    }

    pub fn decompose_fixed(
        self,
        units: &[FixedUnit],
    ) -> Result<SignedMixedDuration, QuantityError> {
        Ok(SignedMixedDuration {
            direction: self.direction(),
            magnitude: self.magnitude().decompose_fixed(units)?,
        })
    }

    pub fn from_fixed_components(
        components: &[FixedComponent],
        remainder: ExactNanoseconds,
        negative: bool,
        rounding: Rounding,
    ) -> Result<Self, QuantityError> {
        let magnitude_rounding = match (negative, rounding) {
            (true, Rounding::Floor) => Rounding::Ceiling,
            (true, Rounding::Ceiling) => Rounding::Floor,
            (_, policy) => policy,
        };

        Ok(Self::new(
            Duration::from_fixed_components(
                components,
                remainder,
                magnitude_rounding,
            )?,
            negative,
        ))
    }
}
