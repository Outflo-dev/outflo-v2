// OUTFLŌ — THE MACHINE
// Owner: Wide temporal numerical representation.
//
// Four unsigned 64-bit limbs.
// Least significant limb first.
// Canonical Time remains 128-bit.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WideCount([u64; 4]);

impl WideCount {
    pub const ZERO: Self = Self([0; 4]);
    pub const MAX: Self = Self([u64::MAX; 4]);

    pub const fn from_limbs(limbs: [u64; 4]) -> Self {
        Self(limbs)
    }

    pub const fn limbs(self) -> [u64; 4] {
        self.0
    }

    pub const fn from_u128(value: u128) -> Self {
        Self([
            value as u64,
            (value >> 64) as u64,
            0,
            0,
        ])
    }

    pub const fn to_u128(self) -> Option<u128> {
        if self.0[2] != 0 || self.0[3] != 0 {
            return None;
        }

        Some(
            self.0[0] as u128
                | ((self.0[1] as u128) << 64)
        )
    }

    pub(super) const fn from_halves(
        high: u128,
        low: u128,
    ) -> Self {
        Self([
            low as u64,
            (low >> 64) as u64,
            high as u64,
            (high >> 64) as u64,
        ])
    }

    pub(super) const fn halves(self) -> (u128, u128) {
        let low = self.0[0] as u128
            | ((self.0[1] as u128) << 64);

        let high = self.0[2] as u128
            | ((self.0[3] as u128) << 64);

        (high, low)
    }

    pub fn bit_length(self) -> u32 {
        for index in (0..4).rev() {
            let limb = self.0[index];

            if limb != 0 {
                return index as u32 * 64
                    + 64 - limb.leading_zeros();
            }
        }

        0
    }

    pub fn checked_mul_add_small(
        self,
        multiplier: u64,
        addend: u64,
    ) -> Option<Self> {
        let mut result = [0u64; 4];
        let mut carry = u128::from(addend);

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

    pub fn div_rem_small(
        self,
        divisor: u64,
    ) -> Option<(Self, u64)> {
        if divisor == 0 {
            return None;
        }

        let divisor = u128::from(divisor);
        let mut quotient = [0u64; 4];
        let mut remainder = 0u128;

        for index in (0..4).rev() {
            let current = (remainder << 64)
                | u128::from(self.0[index]);

            quotient[index] =
                (current / divisor) as u64;

            remainder = current % divisor;
        }

        Some((Self(quotient), remainder as u64))
    }
}

impl fmt::Display for WideCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>)
        -> fmt::Result
    {
        if *self == Self::ZERO {
            return f.write_str("0");
        }

        let mut digits = [0u8; 78];
        let mut index = digits.len();
        let mut remaining = *self;

        while remaining != Self::ZERO {
            let (quotient, remainder) =
                remaining.div_rem_small(10)
                    .ok_or(fmt::Error)?;

            index -= 1;
            digits[index] = b'0' + remainder as u8;

            remaining = quotient;
        }

        let text = std::str::from_utf8(&digits[index..])
            .map_err(|_| fmt::Error)?;

        f.write_str(text)
    }
}

impl std::str::FromStr for WideCount {
    type Err = super::QuantityError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        use super::QuantityError;

        if text.is_empty() {
            return Err(QuantityError::InvalidNumber);
        }

        let mut value = Self::ZERO;

        for digit in text.bytes() {
            if !digit.is_ascii_digit() {
                return Err(QuantityError::InvalidNumber);
            }

            value = value
                .checked_mul_add_small(
                    10,
                    u64::from(digit - b'0'),
                )
                .ok_or(QuantityError::Overflow)?;
        }

        Ok(value)
    }
}
