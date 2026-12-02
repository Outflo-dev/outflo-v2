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
// Initial coverage: 1972 through 2026.

use super::ResolutionError;

const UNIX_EPOCH_MJD: i64 = 40_587;
const MILLISECONDS_PER_DAY: i64 = 86_400_000;

pub const COVERAGE_START_MS: i64 = 63_072_000_000;
pub const COVERAGE_END_MS: i64 = 1_798_761_600_000;

// Effective Modified Julian Date, TAI minus UTC seconds.
const CORRECTIONS: &[(i64, i64)] = &[
    (41_317, 10),
    (41_499, 11),
    (41_683, 12),
    (42_048, 13),
    (42_413, 14),
    (42_778, 15),
    (43_144, 16),
    (43_509, 17),
    (43_874, 18),
    (44_239, 19),
    (44_786, 20),
    (45_151, 21),
    (45_516, 22),
    (46_247, 23),
    (47_161, 24),
    (47_892, 25),
    (48_257, 26),
    (48_804, 27),
    (49_169, 28),
    (49_534, 29),
    (50_083, 30),
    (50_630, 31),
    (51_179, 32),
    (53_736, 33),
    (54_832, 34),
    (56_109, 35),
    (57_204, 36),
    (57_754, 37),
];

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
