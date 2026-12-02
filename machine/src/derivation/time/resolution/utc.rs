// OUTFLŌ — THE MACHINE
// Owner: UTC temporal representation
//
// Modified Julian Date identifies the UTC day.
// Elapsed nanoseconds identify the position within it.
// A UTC day is not assumed to contain 86,400 SI seconds.

use super::ResolutionError;

use super::utc_tai::{
    FIRST_UTC_MJD,
    END_UTC_MJD,
    tai_at_utc_midnight,
};

use super::tai::project_tai_nanoseconds;

use super::super::{
    Instant,
    resolve_si_nanoseconds,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtcDayTime {
    pub mjd: i64,
    pub nanosecond_of_day: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UtcError {
    Resolution(ResolutionError),
    InvalidNanosecondOfDay,
}

impl From<ResolutionError> for UtcError {
    fn from(error: ResolutionError) -> Self {
        Self::Resolution(error)
    }
}

pub fn utc_day_length_nanoseconds(
    mjd: i64,
) -> Result<u64, UtcError> {
    if mjd < FIRST_UTC_MJD {
        return Err(
            ResolutionError::BeforeSupportedHistory.into()
        );
    }

    if mjd >= END_UTC_MJD {
        return Err(
            ResolutionError::BeyondConfirmedCoverage.into()
        );
    }

    let start = tai_at_utc_midnight(mjd)?;
    let end = tai_at_utc_midnight(mjd + 1)?;

    Ok((end - start) as u64)
}

pub fn utc_to_tai_nanoseconds(
    utc: UtcDayTime,
) -> Result<i128, UtcError> {
    let length = utc_day_length_nanoseconds(utc.mjd)?;

    if utc.nanosecond_of_day >= length {
        return Err(UtcError::InvalidNanosecondOfDay);
    }

    let start = tai_at_utc_midnight(utc.mjd)?;

    Ok(start + i128::from(utc.nanosecond_of_day))
}

pub fn tai_nanoseconds_to_utc(
    offset: i128,
) -> Result<UtcDayTime, UtcError> {
    if offset < tai_at_utc_midnight(FIRST_UTC_MJD)? {
        return Err(
            ResolutionError::BeforeSupportedHistory.into()
        );
    }

    if offset >= tai_at_utc_midnight(END_UTC_MJD)? {
        return Err(
            ResolutionError::BeyondConfirmedCoverage.into()
        );
    }

    let mut lower = FIRST_UTC_MJD;
    let mut upper = END_UTC_MJD;

    while upper - lower > 1 {
        let middle = lower + (upper - lower) / 2;

        if tai_at_utc_midnight(middle)? <= offset {
            lower = middle;
        } else {
            upper = middle;
        }
    }

    let start = tai_at_utc_midnight(lower)?;

    Ok(UtcDayTime {
        mjd: lower,
        nanosecond_of_day: (offset - start) as u64,
    })
}

pub fn resolve_utc(
    utc: UtcDayTime,
) -> Result<Instant, UtcError> {
    let offset = utc_to_tai_nanoseconds(utc)?;

    resolve_si_nanoseconds(offset).ok_or(
        ResolutionError::OutsideAbstractTime.into()
    )
}

/// Explicit nearest-nanosecond UTC projection.
/// The original Abstract Time coordinate is unchanged.
pub fn project_utc_nearest_nanosecond(
    instant: Instant,
) -> Result<UtcDayTime, UtcError> {
    let projection = project_tai_nanoseconds(instant);

    tai_nanoseconds_to_utc(
        projection.nearest_nanoseconds()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: u64 = 1_000_000_000;
    const DAY: u64 = 86_400 * SECOND;

    #[test]
    fn preserves_three_distinct_leap_boundary_seconds() {
        let cases = [
            (
                UtcDayTime {
                    mjd: 57_753,
                    nanosecond_of_day: DAY - SECOND,
                },
                1_861_920_035_000_000_000i128,
            ),
            (
                UtcDayTime {
                    mjd: 57_753,
                    nanosecond_of_day: DAY,
                },
                1_861_920_036_000_000_000,
            ),
            (
                UtcDayTime {
                    mjd: 57_754,
                    nanosecond_of_day: 0,
                },
                1_861_920_037_000_000_000,
            ),
        ];

        for (utc, expected) in cases {
            assert_eq!(
                utc_to_tai_nanoseconds(utc),
                Ok(expected)
            );

            assert_eq!(
                tai_nanoseconds_to_utc(expected),
                Ok(utc)
            );

            let instant = resolve_utc(utc).unwrap();

            assert_eq!(
                project_utc_nearest_nanosecond(instant),
                Ok(utc)
            );

            println!(
                "UTC {:?} -> Abstract {} -> UTC {:?}",
                utc,
                instant.coordinate(),
                project_utc_nearest_nanosecond(instant)
                    .unwrap()
            );
        }
    }

    #[test]
    fn derives_actual_day_lengths() {
        assert_eq!(
            utc_day_length_nanoseconds(57_753),
            Ok(DAY + SECOND)
        );

        assert_eq!(
            utc_day_length_nanoseconds(57_754),
            Ok(DAY)
        );

        let mut leap_days = 0;

        for mjd in super::super::utc_tai::FIRST_MODERN_UTC_MJD..END_UTC_MJD {
            match utc_day_length_nanoseconds(mjd).unwrap() {
                length if length == DAY => {}
                length if length == DAY + SECOND => {
                    leap_days += 1;
                }
                length => panic!(
                    "Unexpected UTC day length: {}",
                    length
                ),
            }
        }

        assert_eq!(leap_days, 27);

        println!("Verified positive leap days: {}", leap_days);
    }

    #[test]
    fn rejects_invalid_leap_second_representations() {
        assert_eq!(
            utc_to_tai_nanoseconds(UtcDayTime {
                mjd: 57_754,
                nanosecond_of_day: DAY,
            }),
            Err(UtcError::InvalidNanosecondOfDay)
        );

        assert_eq!(
            utc_to_tai_nanoseconds(UtcDayTime {
                mjd: 57_753,
                nanosecond_of_day: DAY + SECOND,
            }),
            Err(UtcError::InvalidNanosecondOfDay)
        );
    }

    #[test]
    fn recovers_fractional_leap_second() {
        let utc = UtcDayTime {
            mjd: 57_753,
            nanosecond_of_day: DAY + 123_456_789,
        };

        assert_eq!(
            utc_to_tai_nanoseconds(utc),
            Ok(1_861_920_036_123_456_789)
        );

        assert_eq!(
            project_utc_nearest_nanosecond(
                resolve_utc(utc).unwrap()
            ),
            Ok(utc)
        );
    }

    #[test]
    fn preserves_supported_coverage_boundaries() {
        let first = UtcDayTime {
            mjd: FIRST_UTC_MJD,
            nanosecond_of_day: 0,
        };

        let last = UtcDayTime {
            mjd: END_UTC_MJD - 1,
            nanosecond_of_day: DAY - 1,
        };

        for utc in [first, last] {
            assert_eq!(
                project_utc_nearest_nanosecond(
                    resolve_utc(utc).unwrap()
                ),
                Ok(utc)
            );
        }

        assert_eq!(
            tai_nanoseconds_to_utc(
                tai_at_utc_midnight(FIRST_UTC_MJD)
                    .unwrap() - 1
            ),
            Err(
                ResolutionError::BeforeSupportedHistory.into()
            )
        );

        assert_eq!(
            tai_nanoseconds_to_utc(
                tai_at_utc_midnight(END_UTC_MJD).unwrap()
            ),
            Err(
                ResolutionError::BeyondConfirmedCoverage.into()
            )
        );
    }
}

#[cfg(test)]
mod historical_tests {
    use super::*;

    const DAY: u64 = 86_400_000_000_000;

    #[test]
    fn resolves_unix_epoch_as_historical_utc() {
        let utc = UtcDayTime {
            mjd: 40_587,
            nanosecond_of_day: 0,
        };

        assert_eq!(
            utc_to_tai_nanoseconds(utc),
            Ok(378_691_208_000_082_000)
        );

        let instant = resolve_utc(utc).unwrap();

        assert_eq!(
            project_utc_nearest_nanosecond(instant),
            Ok(utc)
        );

        println!(
            "1970 UTC midnight -> Abstract {}",
            instant.coordinate()
        );
    }

    #[test]
    fn derives_historical_day_lengths() {
        // Ordinary rate-adjusted day.
        assert_eq!(
            utc_day_length_nanoseconds(40_587),
            Ok(DAY + 2_592_000)
        );

        // Five-millisecond adjustment entering 1961,
        // plus the preceding day's drift.
        assert_eq!(
            utc_day_length_nanoseconds(37_299),
            Ok(DAY + 6_296_000)
        );

        // Negative 50-millisecond adjustment.
        assert_eq!(
            utc_day_length_nanoseconds(37_511),
            Ok(DAY - 48_704_000)
        );

        // Transition into modern UTC.
        assert_eq!(
            utc_day_length_nanoseconds(41_316),
            Ok(DAY + 110_350_000)
        );
    }

    #[test]
    fn recovers_every_historical_day_boundary() {
        let mut count = 0;

        for mjd in FIRST_UTC_MJD..41_317 {
            let length =
                utc_day_length_nanoseconds(mjd).unwrap();

            for elapsed in [0, length / 2, length - 1] {
                let utc = UtcDayTime {
                    mjd,
                    nanosecond_of_day: elapsed,
                };

                let instant = resolve_utc(utc).unwrap();

                assert_eq!(
                    project_utc_nearest_nanosecond(instant),
                    Ok(utc)
                );

                count += 1;
            }
        }

        assert_eq!(count, 13_149);

        println!("Historical UTC recoveries: {}", count);
    }
}

/// Nominal UTC clock reading within a UTC day.
///
/// Unlike UtcDayTime, this quantity is expressed in
/// nominal UTC clock nanoseconds, not elapsed SI
/// nanoseconds.
///
/// Historical fractional adjustments use the published
/// affine rate model and the resolved UTC day boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtcClockTime {
    pub mjd: i64,
    pub clock_nanosecond_of_day: u64,
}

pub(super) const NOMINAL_DAY_NS: u128 = 86_400_000_000_000;

/// Round an unsigned rational to nearest integer,
/// with ties rounded to even.
fn round_ratio(numerator: u128, denominator: u128) -> u128 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;

    if remainder * 2 > denominator
        || (
            remainder * 2 == denominator
            && quotient % 2 != 0
        )
    {
        quotient + 1
    } else {
        quotient
    }
}

pub fn utc_clock_to_elapsed(
    clock: UtcClockTime,
) -> Result<UtcDayTime, UtcError> {
    let length =
        u128::from(utc_day_length_nanoseconds(clock.mjd)?);

    let drift = u128::from(
        super::utc_tai::utc_clock_drift_nanoseconds_per_day(
            clock.mjd
        )?
    );

    let numerator =
        u128::from(clock.clock_nanosecond_of_day)
        * (NOMINAL_DAY_NS + drift);

    // Reject clock readings outside the actual day,
    // before rounding.
    if numerator >= length * NOMINAL_DAY_NS {
        return Err(UtcError::InvalidNanosecondOfDay);
    }

    let elapsed = round_ratio(
        numerator,
        NOMINAL_DAY_NS
    );

    // Rounding must not cross into the following day.
    if elapsed >= length {
        return Err(UtcError::InvalidNanosecondOfDay);
    }

    Ok(UtcDayTime {
        mjd: clock.mjd,
        nanosecond_of_day: elapsed as u64,
    })
}

/// Project elapsed SI time onto the nearest valid
/// nominal UTC clock nanosecond.
///
/// Historical rate-adjusted clocks cannot represent
/// every elapsed SI nanosecond exactly.
pub fn elapsed_to_utc_clock_nearest_nanosecond(
    elapsed: UtcDayTime,
) -> Result<UtcClockTime, UtcError> {
    let length =
        utc_day_length_nanoseconds(elapsed.mjd)?;

    if elapsed.nanosecond_of_day >= length {
        return Err(UtcError::InvalidNanosecondOfDay);
    }

    let drift = u128::from(
        super::utc_tai::utc_clock_drift_nanoseconds_per_day(
            elapsed.mjd
        )?
    );

    let nominal = round_ratio(
        u128::from(elapsed.nanosecond_of_day)
            * NOMINAL_DAY_NS,
        NOMINAL_DAY_NS + drift
    );

    let mut clock = UtcClockTime {
        mjd: elapsed.mjd,
        clock_nanosecond_of_day: nominal as u64,
    };

    // Keep the projected reading within its original day.
    if let Err(UtcError::InvalidNanosecondOfDay) =
        utc_clock_to_elapsed(clock)
    {
        clock.clock_nanosecond_of_day -= 1;
    }

    utc_clock_to_elapsed(clock)?;

    Ok(clock)
}

pub fn resolve_utc_clock(
    clock: UtcClockTime,
) -> Result<Instant, UtcError> {
    resolve_utc(utc_clock_to_elapsed(clock)?)
}

/// Explicit nearest-nanosecond clock projection.
/// Does not alter the underlying Abstract Time coordinate.
pub fn project_utc_clock_nearest_nanosecond(
    instant: Instant,
) -> Result<UtcClockTime, UtcError> {
    let elapsed =
        project_utc_nearest_nanosecond(instant)?;

    elapsed_to_utc_clock_nearest_nanosecond(elapsed)
}

#[cfg(test)]
mod clock_tests {
    use super::*;

    const DAY: u64 = 86_400_000_000_000;

    #[test]
    fn resolves_historical_clock_rate() {
        // January 1, 1970, nominal UTC noon.
        let clock = UtcClockTime {
            mjd: 40_587,
            clock_nanosecond_of_day: DAY / 2,
        };

        let elapsed =
            utc_clock_to_elapsed(clock).unwrap();

        assert_eq!(
            elapsed.nanosecond_of_day,
            43_200_001_296_000
        );

        assert_eq!(
            utc_to_tai_nanoseconds(elapsed),
            Ok(378_734_408_001_378_000)
        );

        let instant =
            resolve_utc_clock(clock).unwrap();

        assert_eq!(
            project_utc_clock_nearest_nanosecond(instant),
            Ok(clock)
        );

        println!("Historical clock: {:?}", clock);
        println!("Elapsed SI time: {:?}", elapsed);
        println!("Abstract Time: {}", instant.coordinate());
    }

    #[test]
    fn accounts_for_fractional_clock_adjustments() {
        // July 31, 1961: negative 50 ms adjustment.
        let clock = UtcClockTime {
            mjd: 37_511,
            clock_nanosecond_of_day: DAY - 50_000_000,
        };

        assert_eq!(
            utc_clock_to_elapsed(clock)
                .unwrap().nanosecond_of_day,
            DAY - 48_704_001
        );

        assert_eq!(
            utc_clock_to_elapsed(UtcClockTime {
                mjd: 37_511,
                clock_nanosecond_of_day:
                    DAY - 49_999_999,
            }),
            Err(UtcError::InvalidNanosecondOfDay)
        );

        // December 31, 1960: positive adjustment.
        let clock = UtcClockTime {
            mjd: 37_299,
            clock_nanosecond_of_day: DAY + 1_000_000,
        };

        let instant =
            resolve_utc_clock(clock).unwrap();

        assert_eq!(
            project_utc_clock_nearest_nanosecond(instant),
            Ok(clock)
        );
    }

    #[test]
    fn preserves_modern_leap_second_clock_readings() {
        let clock = UtcClockTime {
            mjd: 57_753,
            clock_nanosecond_of_day: DAY + 123_456_789,
        };

        assert_eq!(
            utc_clock_to_elapsed(clock),
            Ok(UtcDayTime {
                mjd: clock.mjd,
                nanosecond_of_day:
                    clock.clock_nanosecond_of_day,
            })
        );

        assert_eq!(
            project_utc_clock_nearest_nanosecond(
                resolve_utc_clock(clock).unwrap()
            ),
            Ok(clock)
        );
    }

    #[test]
    fn exercises_every_historical_clock_day() {
        let mut count = 0;

        for mjd in FIRST_UTC_MJD..41_317 {
            let length =
                utc_day_length_nanoseconds(mjd).unwrap();

            for position in [0, length / 2, length - 1] {
                let elapsed = UtcDayTime {
                    mjd,
                    nanosecond_of_day: position,
                };

                let clock =
                    elapsed_to_utc_clock_nearest_nanosecond(
                        elapsed
                    ).unwrap();

                let recovered =
                    utc_clock_to_elapsed(clock).unwrap();

                assert_eq!(recovered.mjd, mjd);

                assert!(
                    recovered.nanosecond_of_day
                        .abs_diff(position) <= 1
                );

                let instant =
                    resolve_utc_clock(clock).unwrap();

                assert_eq!(
                    project_utc_clock_nearest_nanosecond(
                        instant
                    ),
                    Ok(clock)
                );

                count += 1;
            }
        }

        assert_eq!(count, 13_149);

        println!("Historical clock projections: {}", count);
    }
}
