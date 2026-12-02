// OUTFLŌ — THE MACHINE
// Owner: Unix temporal resolution
//
// Input: POSIX milliseconds under ordinary UTC mapping.
// No leap-second or smeared-clock identification is inferred.

use super::ResolutionError;
use super::utc_tai::tai_minus_utc_seconds;
use super::super::{Instant, resolve_si_nanoseconds};

const UNIX_TO_TAI_REFERENCE_SECONDS: i128 = 378_691_200;
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;
const NANOSECONDS_PER_MILLISECOND: i128 = 1_000_000;

pub fn unix_milliseconds_to_tai_nanoseconds(
    unix_ms: i64,
) -> Result<i128, ResolutionError> {
    let correction =
        i128::from(tai_minus_utc_seconds(unix_ms)?);

    let epoch_and_correction =
        UNIX_TO_TAI_REFERENCE_SECONDS + correction;

    Ok(
        i128::from(unix_ms) * NANOSECONDS_PER_MILLISECOND
        + epoch_and_correction * NANOSECONDS_PER_SECOND
    )
}

pub fn resolve_unix_milliseconds(
    unix_ms: i64,
) -> Result<Instant, ResolutionError> {
    let offset =
        unix_milliseconds_to_tai_nanoseconds(unix_ms)?;

    resolve_si_nanoseconds(offset)
        .ok_or(ResolutionError::OutsideAbstractTime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_1972_reference() {
        assert_eq!(
            unix_milliseconds_to_tai_nanoseconds(
                63_072_000_000
            ),
            Ok(441_763_210_000_000_000)
        );

        assert_eq!(
            resolve_unix_milliseconds(63_072_000_000)
                .unwrap().coordinate(),
            172_590_124_041_632_351_489_468_813_056
        );
    }

    #[test]
    fn resolves_2017_reference() {
        assert_eq!(
            unix_milliseconds_to_tai_nanoseconds(
                1_483_228_800_000
            ),
            Ok(1_861_920_037_000_000_000)
        );

        assert_eq!(
            resolve_unix_milliseconds(1_483_228_800_000)
                .unwrap().coordinate(),
            727_423_657_894_532_904_688_167_168_824
        );
    }

    #[test]
    fn preserves_millisecond_resolution() {
        assert_eq!(
            resolve_unix_milliseconds(1_483_228_800_001)
                .unwrap().coordinate(),
            727_423_657_894_923_589_381_085_876_001
        );
    }

    #[test]
    fn accounts_for_leap_second_boundary() {
        let before =
            unix_milliseconds_to_tai_nanoseconds(
                1_483_228_799_999
            ).unwrap();

        let after =
            unix_milliseconds_to_tai_nanoseconds(
                1_483_228_800_000
            ).unwrap();

        assert_eq!(after - before, 1_001_000_000);
    }

    #[test]
    fn rejects_unsupported_history() {
        assert_eq!(
            resolve_unix_milliseconds(0),
            Err(ResolutionError::BeforeSupportedHistory)
        );
    }
}

/// Recover an exact Unix millisecond representation.
///
/// Some(timestamp): exact canonical coordinate match.
/// None: no exact match within supported Unix coverage.
///
/// Does not round, extrapolate or silently collapse
/// leap-second intervals into ordinary Unix timestamps.
pub fn resolve_abstract_time_to_unix_milliseconds(
    instant: Instant,
) -> Result<Option<i64>, ResolutionError> {
    use super::utc_tai::{
        COVERAGE_START_MS,
        COVERAGE_END_MS,
    };

    let mut lower = COVERAGE_START_MS;
    let mut upper = COVERAGE_END_MS;

    // Find the first Unix millisecond whose resolved
    // coordinate is not less than the requested Instant.
    while lower < upper {
        let middle = lower + (upper - lower) / 2;

        let resolved = resolve_unix_milliseconds(middle)?;

        if resolved < instant {
            lower = middle + 1;
        } else {
            upper = middle;
        }
    }

    if lower == COVERAGE_END_MS {
        return Ok(None);
    }

    let resolved = resolve_unix_milliseconds(lower)?;

    if resolved == instant {
        Ok(Some(lower))
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod reverse_tests {
    use super::*;

    use super::super::utc_tai::{
        COVERAGE_START_MS,
        COVERAGE_END_MS,
    };

    #[test]
    fn recovers_independent_reference_coordinate() {
        let instant = Instant::from_coordinate(
            727_423_657_894_532_904_688_167_168_824
        );

        assert_eq!(
            resolve_abstract_time_to_unix_milliseconds(
                instant
            ),
            Ok(Some(1_483_228_800_000))
        );
    }

    #[test]
    fn preserves_unix_round_trip() {
        let timestamps = [
            COVERAGE_START_MS,
            COVERAGE_START_MS + 1,
            1_483_228_799_999,
            1_483_228_800_000,
            1_483_228_800_001,
            1_700_000_000_123,
            COVERAGE_END_MS - 1,
        ];

        for original in timestamps {
            let instant =
                resolve_unix_milliseconds(original)
                    .unwrap();

            let recovered =
                resolve_abstract_time_to_unix_milliseconds(
                    instant
                ).unwrap();

            assert_eq!(recovered, Some(original));

            println!(
                "Unix: {} -> Abstract: {} -> Unix: {}",
                original,
                instant.coordinate(),
                recovered.unwrap()
            );
        }
    }

    #[test]
    fn refuses_silent_precision_loss() {
        let instant =
            resolve_unix_milliseconds(
                1_483_228_800_000
            ).unwrap();

        let between = instant.advance(1).unwrap();

        assert_eq!(
            resolve_abstract_time_to_unix_milliseconds(
                between
            ),
            Ok(None)
        );
    }

    #[test]
    fn refuses_unrepresentable_leap_second() {
        let after =
            unix_milliseconds_to_tai_nanoseconds(
                1_483_228_800_000
            ).unwrap();

        let during_leap =
            resolve_si_nanoseconds(
                after - 500_000_000
            ).unwrap();

        assert_eq!(
            resolve_abstract_time_to_unix_milliseconds(
                during_leap
            ),
            Ok(None)
        );
    }

    #[test]
    fn refuses_coordinates_outside_supported_coverage() {
        for instant in [
            Instant::MIN,
            Instant::ZERO,
            Instant::MAX,
        ] {
            assert_eq!(
                resolve_abstract_time_to_unix_milliseconds(
                    instant
                ),
                Ok(None)
            );
        }
    }
}
