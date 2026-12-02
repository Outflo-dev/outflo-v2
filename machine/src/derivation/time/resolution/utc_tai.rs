// OUTFLŌ — THE MACHINE
// Owner: UTC–TAI relationship
//
// Scientific provenance:
// US Naval Observatory — tai-utc.dat
// https://maia.usno.navy.mil/ser7/tai-utc.dat
//
// IERS Bulletin C 72 — July 6, 2026
// https://datacenter.iers.org/data/html/bulletinc-072.html
//
// Reference coverage is owned by reference.rs.

use super::ResolutionError;

mod reference;

pub use reference::{
    COVERAGE_START_MS,
    COVERAGE_END_MS,
    UTC_REFERENCE_VERSION,
};

use reference::{
    CORRECTIONS,
    HISTORICAL_CORRECTIONS,
};

pub(super) const UNIX_EPOCH_MJD: i64 = 40_587;
const MILLISECONDS_PER_DAY: i64 = 86_400_000;


// Effective Modified Julian Date, TAI minus UTC seconds.

pub fn tai_minus_utc_seconds(
    unix_ms: i64,
) -> Result<i64, ResolutionError> {
    if unix_ms < COVERAGE_START_MS {
        return Err(ResolutionError::BeforeSupportedHistory);
    }

    if unix_ms >= COVERAGE_END_MS {
        return Err(ResolutionError::BeyondConfirmedCoverage);
    }

    let mjd = UNIX_EPOCH_MJD
        + unix_ms.div_euclid(MILLISECONDS_PER_DAY);

    let position = CORRECTIONS.partition_point(
        |&(effective, _)| effective <= mjd
    );

    Ok(CORRECTIONS[position - 1].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_initial_correction() {
        assert_eq!(
            tai_minus_utc_seconds(COVERAGE_START_MS),
            Ok(10)
        );
    }

    #[test]
    fn resolves_all_correction_boundaries() {
        for pair in CORRECTIONS.windows(2) {
            let (effective, correction) = pair[1];

            let unix_ms = (effective - UNIX_EPOCH_MJD)
                * MILLISECONDS_PER_DAY;

            assert_eq!(
                tai_minus_utc_seconds(unix_ms - 1),
                Ok(pair[0].1)
            );

            assert_eq!(
                tai_minus_utc_seconds(unix_ms),
                Ok(correction)
            );
        }
    }

    #[test]
    fn enforces_confirmed_coverage() {
        assert_eq!(
            tai_minus_utc_seconds(COVERAGE_START_MS - 1),
            Err(ResolutionError::BeforeSupportedHistory)
        );

        assert_eq!(
            tai_minus_utc_seconds(COVERAGE_END_MS - 1),
            Ok(37)
        );

        assert_eq!(
            tai_minus_utc_seconds(COVERAGE_END_MS),
            Err(ResolutionError::BeyondConfirmedCoverage)
        );
    }
}

// Shared scientific reference and nominal time conversion.

const UNIX_TO_TAI_REFERENCE_SECONDS: i128 = 378_691_200;

pub(super) const FIRST_MODERN_UTC_MJD: i64 =
    UNIX_EPOCH_MJD
    + COVERAGE_START_MS / MILLISECONDS_PER_DAY;

pub(super) const END_UTC_MJD: i64 =
    UNIX_EPOCH_MJD
    + COVERAGE_END_MS / MILLISECONDS_PER_DAY;

pub(super) fn tai_nanoseconds_for_nominal_unix_ms(
    unix_ms: i64,
    correction: i64,
) -> i128 {
    i128::from(unix_ms) * 1_000_000
        + (
            UNIX_TO_TAI_REFERENCE_SECONDS
            + i128::from(correction)
        ) * 1_000_000_000
}

/// Resolve a UTC midnight, including the exclusive
/// coverage boundary needed to determine day length.
pub(super) fn tai_at_utc_midnight(
    mjd: i64,
) -> Result<i128, ResolutionError> {
    if mjd < FIRST_UTC_MJD {
        return Err(ResolutionError::BeforeSupportedHistory);
    }

    if mjd > END_UTC_MJD {
        return Err(ResolutionError::BeyondConfirmedCoverage);
    }

    let unix_ms =
        (mjd - UNIX_EPOCH_MJD) * MILLISECONDS_PER_DAY;

    if mjd < FIRST_MODERN_UTC_MJD {
        let correction_ns =
            historical_midnight_correction_nanoseconds(mjd)?;

        return Ok(
            tai_nanoseconds_for_nominal_unix_ms(unix_ms, 0)
            + i128::from(correction_ns)
        );
    }

    // The versioned reference supplies the correction
    // at the exclusive coverage boundary.
    let correction = tai_minus_utc_seconds(
        unix_ms.min(COVERAGE_END_MS - 1)
    )?;

    Ok(tai_nanoseconds_for_nominal_unix_ms(
        unix_ms,
        correction,
    ))
}

// Historical UTC reference data.
//
// 1961 onward:
// https://maia.usno.navy.mil/ser7/tai-utc.dat
//
// 1960 reference extension:
// ERFA eraDat, citing the 1992 Explanatory Supplement,
// section 2.58.1, page 87.
//
// https://github.com/liberfa/erfa/blob/master/src/dat.c
//
// Reference coefficients are represented as integer
// nanoseconds, not floating-point seconds.

pub(super) const FIRST_UTC_MJD: i64 = 36_934;

// Effective MJD, base offset in nanoseconds,
// reference MJD, drift in nanoseconds per nominal day.


/// Historical TAI minus UTC at UTC midnight.
///
/// Exact evaluation of the published reference model.
/// Does not imply that historical clocks possessed
/// nanosecond observational accuracy.
pub fn historical_midnight_correction_nanoseconds(
    mjd: i64,
) -> Result<i64, ResolutionError> {
    if mjd < FIRST_UTC_MJD {
        return Err(ResolutionError::BeforeSupportedHistory);
    }

    if mjd >= FIRST_MODERN_UTC_MJD {
        return Err(ResolutionError::BeyondConfirmedCoverage);
    }

    let position = HISTORICAL_CORRECTIONS.partition_point(
        |&(effective, _, _, _)| effective <= mjd
    );

    let (_, base, reference, drift) =
        HISTORICAL_CORRECTIONS[position - 1];

    Ok(base + (mjd - reference) * drift)
}

#[cfg(test)]
mod historical_reference_tests {
    use super::*;

    #[test]
    fn resolves_historical_reference_midnights() {
        let cases = [
            (36_934, 943_482_000),
            (37_300, 1_422_818_000),
            (37_665, 1_845_858_000),
            (39_126, 4_313_170_000),
            (40_587, 8_000_082_000),
        ];

        for (mjd, expected) in cases {
            assert_eq!(
                historical_midnight_correction_nanoseconds(mjd),
                Ok(expected)
            );
        }
    }

    #[test]
    fn preserves_historical_reference_boundaries() {
        assert_eq!(
            historical_midnight_correction_nanoseconds(
                FIRST_UTC_MJD - 1
            ),
            Err(ResolutionError::BeforeSupportedHistory)
        );

        assert_eq!(
            historical_midnight_correction_nanoseconds(
                FIRST_MODERN_UTC_MJD
            ),
            Err(ResolutionError::BeyondConfirmedCoverage)
        );
    }
}

/// Historical rate correction per nominal UTC day.
///
/// Modern UTC has no rate correction relative to TAI.
/// Leap-second adjustments are handled by day boundaries.
pub(super) fn utc_clock_drift_nanoseconds_per_day(
    mjd: i64,
) -> Result<u64, ResolutionError> {
    if mjd < FIRST_UTC_MJD {
        return Err(ResolutionError::BeforeSupportedHistory);
    }

    if mjd >= END_UTC_MJD {
        return Err(ResolutionError::BeyondConfirmedCoverage);
    }

    if mjd >= FIRST_MODERN_UTC_MJD {
        return Ok(0);
    }

    let position = HISTORICAL_CORRECTIONS.partition_point(
        |&(effective, _, _, _)| effective <= mjd
    );

    Ok(HISTORICAL_CORRECTIONS[position - 1].3 as u64)
}
