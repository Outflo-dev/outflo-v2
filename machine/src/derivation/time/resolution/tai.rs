// OUTFLŌ — THE MACHINE
// Owner: Atomic Time projection
//
// Reference and quantum remain owned by Abstract Time.
// Projection preserves the exact fractional remainder.
// Rounding is explicit.

use super::super::{Instant, quantum};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaiNanosecondProjection {
    floor: i128,
    remainder: u128,
}

impl TaiNanosecondProjection {
    /// Whole SI nanoseconds, rounded toward negative infinity.
    pub fn floor_nanoseconds(self) -> i128 {
        self.floor
    }

    /// Exact fraction of one SI nanosecond above the floor.
    pub fn fractional_nanosecond(self) -> (u128, u128) {
        (self.remainder, quantum().1)
    }

    /// Nearest SI nanosecond, with ties rounded to even.
    pub fn nearest_nanoseconds(self) -> i128 {
        let half = quantum().1 / 2;

        if self.remainder > half
            || (
                self.remainder == half
                && self.floor.rem_euclid(2) != 0
            )
        {
            self.floor + 1
        } else {
            self.floor
        }
    }
}

/// Project any canonical coordinate into an exact rational
/// SI-nanosecond offset from the TAI reference.
///
/// Integer arithmetic only.
/// No intermediate product exceeds native 128-bit capacity.
pub fn project_tai_nanoseconds(
    instant: Instant,
) -> TaiNanosecondProjection {
    let (span_seconds, denominator) = quantum();

    let span_ns = span_seconds * 1_000_000_000;

    debug_assert!(denominator.is_power_of_two());
    debug_assert!(span_ns < denominator);

    let shift = denominator.trailing_zeros();
    let mask = denominator - 1;

    let coordinate = instant.coordinate();
    let magnitude = coordinate.unsigned_abs();

    let mut quotient = 0u128;
    let mut remainder = 0u128;

    for bit in (0..i128::BITS).rev() {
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

    let whole = quotient as i128;

    if coordinate >= 0 {
        TaiNanosecondProjection {
            floor: whole,
            remainder,
        }
    } else if remainder == 0 {
        TaiNanosecondProjection {
            floor: -whole,
            remainder: 0,
        }
    } else {
        TaiNanosecondProjection {
            floor: -whole - 1,
            remainder: denominator - remainder,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::resolve_si_nanoseconds;

    #[test]
    fn preserves_atomic_reference() {
        let projection =
            project_tai_nanoseconds(Instant::ZERO);

        assert_eq!(projection.floor_nanoseconds(), 0);

        assert_eq!(
            projection.fractional_nanosecond(),
            (0, quantum().1)
        );

        assert_eq!(projection.nearest_nanoseconds(), 0);
    }

    #[test]
    fn preserves_fractional_coordinates() {
        let positive =
            project_tai_nanoseconds(
                Instant::from_coordinate(1)
            );

        assert_eq!(positive.floor_nanoseconds(), 0);

        assert_eq!(
            positive.fractional_nanosecond().0,
            435_494_880_000_000_000_000_000_000
        );

        let negative =
            project_tai_nanoseconds(
                Instant::from_coordinate(-1)
            );

        assert_eq!(negative.floor_nanoseconds(), -1);

        assert_eq!(
            negative.fractional_nanosecond().0
                + positive.fractional_nanosecond().0,
            quantum().1
        );

        assert_eq!(positive.nearest_nanoseconds(), 0);
        assert_eq!(negative.nearest_nanoseconds(), 0);
    }

    #[test]
    fn projects_full_coordinate_domain() {
        let span: i128 =
            435_494_880_000_000_000_000_000_000;

        let minimum =
            project_tai_nanoseconds(Instant::MIN);

        assert_eq!(minimum.floor_nanoseconds(), -span);
        assert_eq!(minimum.fractional_nanosecond().0, 0);

        let maximum =
            project_tai_nanoseconds(Instant::MAX);

        assert_eq!(
            maximum.floor_nanoseconds(),
            span - 1
        );

        assert_eq!(
            maximum.fractional_nanosecond().0,
            quantum().1 - span as u128
        );

        assert_eq!(maximum.nearest_nanoseconds(), span);
    }

    #[test]
    fn recovers_signed_nanosecond_inputs() {
        let offsets: [i128; 9] = [
            -1_000_000_001,
            -1_000_000_000,
            -1_000_000,
            -1,
            0,
            1,
            1_000_000,
            1_000_000_000,
            1_000_000_001,
        ];

        for original in offsets {
            let instant =
                resolve_si_nanoseconds(original).unwrap();

            let projection =
                project_tai_nanoseconds(instant);

            assert_eq!(
                projection.nearest_nanoseconds(),
                original
            );
        }
    }

    #[test]
    fn rounds_halfway_values_to_even() {
        let coordinate = 1i128 << 103;

        let cases = [
            (coordinate, 25_957_517_623_901_367_188i128),
            (coordinate * 3, 77_872_552_871_704_101_562),
            (-coordinate, -25_957_517_623_901_367_188),
            (-coordinate * 3, -77_872_552_871_704_101_562),
        ];

        for (coordinate, expected) in cases {
            let projection =
                project_tai_nanoseconds(
                    Instant::from_coordinate(coordinate)
                );

            assert_eq!(
                projection.fractional_nanosecond().0,
                quantum().1 / 2
            );

            assert_eq!(
                projection.nearest_nanoseconds(),
                expected
            );
        }
    }

    #[test]
    fn projects_previous_verified_reference() {
        let instant = Instant::from_coordinate(
            849_651_083_086_799_287_273_142_662_432
        );

        let projection =
            project_tai_nanoseconds(instant);

        assert_eq!(
            projection.floor_nanoseconds(),
            2_174_774_436_999_999_999
        );

        assert_eq!(
            projection.fractional_nanosecond().0,
            170_141_183_460_413_715_899_827_628_579_884_105_728
        );

        assert_eq!(
            projection.nearest_nanoseconds(),
            2_174_774_437_000_000_000
        );

        println!("Abstract: {}", instant.coordinate());
        println!("Projection: {:#?}", projection);
        println!(
            "Nearest TAI nanoseconds: {}",
            projection.nearest_nanoseconds()
        );
    }
}
