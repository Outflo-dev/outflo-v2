// OUTFLŌ — THE MACHINE
// Owner: Abstract Time mathematics
// Definition: Clock Definition v1
// Reference: Machine Constitution v1

pub const SPAN_SI_SECONDS: u128 =
    435_494_880_000_000_000;

pub const COORDINATE_CAPACITY: u128 = 1u128 << 127;

pub const REFERENCE_TAI: &str =
    "1958-01-01 00:00:00 TAI";

const SPAN_SI_NANOSECONDS: u128 =
    SPAN_SI_SECONDS * 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Instant(i128);

impl Instant {
    pub const MIN: Self = Self(i128::MIN);
    pub const ZERO: Self = Self(0);
    pub const MAX: Self = Self(i128::MAX);

    pub const fn from_coordinate(coordinate: i128) -> Self {
        Self(coordinate)
    }

    pub const fn coordinate(self) -> i128 {
        self.0
    }

    /// Exact unsigned distance in Outfloseconds.
    pub fn distance(self, other: Self) -> u128 {
        self.0.abs_diff(other.0)
    }

    pub fn advance(self, outfloseconds: u128) -> Option<Self> {
        self.0.checked_add_unsigned(outfloseconds).map(Self)
    }

    pub fn retreat(self, outfloseconds: u128) -> Option<Self> {
        self.0.checked_sub_unsigned(outfloseconds).map(Self)
    }
}

/// Exact SI seconds per Outflosecond.
pub const fn quantum() -> (u128, u128) {
    (SPAN_SI_SECONDS, COORDINATE_CAPACITY)
}

/// Resolve a signed SI-nanosecond offset from the TAI reference.
///
/// Uses integer arithmetic throughout.
/// Rounds toward negative infinity, preserving Clock v1.
/// Returns None for offsets outside the coordinate domain.
///
/// Nanoseconds are input units, not canonical Machine Time.
pub fn resolve_si_nanoseconds(offset: i128) -> Option<Instant> {
    let magnitude = offset.unsigned_abs();

    if magnitude > SPAN_SI_NANOSECONDS {
        return None;
    }

    if magnitude == SPAN_SI_NANOSECONDS {
        return if offset < 0 {
            Some(Instant::MIN)
        } else {
            None
        };
    }

    // Compute magnitude * 2^127 / span without
    // overflowing a native 128-bit integer.
    let mut remainder = magnitude;
    let mut quotient = 0u128;

    for _ in 0..127 {
        remainder <<= 1;
        quotient <<= 1;

        if remainder >= SPAN_SI_NANOSECONDS {
            remainder -= SPAN_SI_NANOSECONDS;
            quotient |= 1;
        }
    }

    if offset >= 0 {
        return i128::try_from(quotient).ok().map(Instant);
    }

    // Negative coordinates require floor, not truncation.
    let rounded = quotient + u128::from(remainder != 0);

    if rounded == COORDINATE_CAPACITY {
        Some(Instant::MIN)
    } else {
        i128::try_from(rounded).ok().map(|value| Instant(-value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_clock_definition_v1() {
        assert_eq!(
            quantum(),
            (435_494_880_000_000_000, 1u128 << 127)
        );

        assert_eq!(Instant::MIN.coordinate(), i128::MIN);
        assert_eq!(Instant::ZERO.coordinate(), 0);
        assert_eq!(Instant::MAX.coordinate(), i128::MAX);
    }

    #[test]
    fn resolves_exact_positive_offsets() {
        assert_eq!(
            resolve_si_nanoseconds(1).unwrap().coordinate(),
            390_684_692_918
        );

        assert_eq!(
            resolve_si_nanoseconds(1_000_000).unwrap().coordinate(),
            390_684_692_918_707_176
        );

        assert_eq!(
            resolve_si_nanoseconds(1_000_000_000)
                .unwrap().coordinate(),
            390_684_692_918_707_176_836
        );
    }

    #[test]
    fn preserves_negative_floor_resolution() {
        assert_eq!(
            resolve_si_nanoseconds(-1).unwrap().coordinate(),
            -390_684_692_919
        );

        assert_eq!(
            resolve_si_nanoseconds(-1_000_000_000)
                .unwrap().coordinate(),
            -390_684_692_918_707_176_837
        );

        assert_eq!(
            resolve_si_nanoseconds(0),
            Some(Instant::ZERO)
        );
    }

    #[test]
    fn resolves_span_boundaries() {
        let span = SPAN_SI_NANOSECONDS as i128;

        assert_eq!(
            resolve_si_nanoseconds(-span),
            Some(Instant::MIN)
        );

        assert!(resolve_si_nanoseconds(span).is_none());
        assert!(resolve_si_nanoseconds(-span - 1).is_none());

        assert_eq!(
            resolve_si_nanoseconds(span - 1)
                .unwrap().coordinate(),
            170_141_183_460_469_231_731_687_303_325_199_412_809
        );
    }

    #[test]
    fn derives_distances_without_overflow() {
        assert_eq!(
            Instant::MIN.distance(Instant::MAX),
            u128::MAX
        );

        assert_eq!(
            Instant::ZERO.distance(Instant::ZERO),
            0
        );

        assert_eq!(
            Instant::MIN.advance(u128::MAX),
            Some(Instant::MAX)
        );

        assert_eq!(
            Instant::MAX.retreat(u128::MAX),
            Some(Instant::MIN)
        );

        assert!(Instant::MAX.advance(1).is_none());
        assert!(Instant::MIN.retreat(1).is_none());
    }
}
