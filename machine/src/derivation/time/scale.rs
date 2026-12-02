// OUTFLŌ — THE MACHINE
// Owner: Exact coordinate magnitude scaling.
//
// Extracted from the existing atomic projection.
// Both durations and atomic offsets consume this
// calculation. Clock Definition v1 remains unchanged.

use super::quantum;

pub(super) const fn nanosecond_scale() -> (u128, u128) {
    let (seconds, denominator) = quantum();

    (seconds * 1_000_000_000, denominator)
}

/// Exact unsigned coordinate magnitude expressed as
/// whole SI nanoseconds and a fractional numerator.
///
/// The denominator is owned by the Clock quantum.
/// Accepts the entire unsigned 128-bit domain.
pub(super) fn project_magnitude(
    magnitude: u128,
) -> (u128, u128) {
    let (span_ns, denominator) = nanosecond_scale();

    debug_assert!(denominator.is_power_of_two());
    debug_assert!(span_ns < denominator);

    let shift = denominator.trailing_zeros();
    let mask = denominator - 1;

    let mut quotient = 0u128;
    let mut remainder = 0u128;

    for bit in (0..u128::BITS).rev() {
        let doubled = remainder << 1;

        quotient = (quotient << 1)
            + (doubled >> shift);

        remainder = doubled & mask;

        if magnitude & (1u128 << bit) != 0 {
            let sum = remainder + span_ns;

            quotient += sum >> shift;
            remainder = sum & mask;
        }
    }

    (quotient, remainder)
}

/// Compute the exact quotient and remainder of
/// a * b / denominator without constructing
/// the potentially 256-bit intermediate product.
///
/// None indicates an invalid denominator or a
/// quotient outside the unsigned 128-bit domain.
pub(super) fn multiply_divide(
    a: u128,
    b: u128,
    denominator: u128,
) -> Option<(u128, u128)> {
    if denominator == 0 {
        return None;
    }

    let a_whole = a / denominator;
    let a_remainder = a % denominator;

    let mut quotient = 0u128;
    let mut remainder = 0u128;

    for bit in (0..u128::BITS).rev() {
        // Double the remainder without overflow.
        let complement = denominator - remainder;

        let carry = if remainder >= complement {
            remainder -= complement;
            1
        } else {
            remainder += remainder;
            0
        };

        quotient = quotient
            .checked_mul(2)?
            .checked_add(carry)?;

        if b & (1u128 << bit) != 0 {
            quotient =
                quotient.checked_add(a_whole)?;

            let complement =
                denominator - a_remainder;

            if remainder >= complement {
                remainder -= complement;

                quotient =
                    quotient.checked_add(1)?;
            } else {
                remainder += a_remainder;
            }
        }
    }

    Some((quotient, remainder))
}
