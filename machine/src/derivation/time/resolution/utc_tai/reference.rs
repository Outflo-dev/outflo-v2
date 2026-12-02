// OUTFLŌ — THE MACHINE
// Owner: Versioned UTC reference information.
//
// References:
//
// US Naval Observatory — tai-utc.dat
// https://maia.usno.navy.mil/ser7/tai-utc.dat
//
// IERS Bulletin C72 — July 6, 2026
// https://datacenter.iers.org/data/html/bulletinc-072.html
//
// IANA tzdb 2026f — leap-seconds.list
// https://github.com/eggert/tz/blob/2026f/leap-seconds.list
//
// CGPM Resolution 5 (2026)
// https://www.bipm.org/en/cgpm-2026/resolution-5
//
// Continuous UTC transition: May 20, 2027.
//
// Historical extension:
// https://github.com/liberfa/erfa/blob/master/src/dat.c
//
// Reference maintenance does not redefine Abstract Time.

pub const UTC_REFERENCE_VERSION: &str =
    "IERS-C72 / IANA-2026f";

pub const COVERAGE_START_MS: i64 =
    63_072_000_000;

// Published NTP expiration timestamp.
const EXPIRATION_NTP_SECONDS: i64 =
    4_023_129_600;

const NTP_TO_UNIX_SECONDS: i64 =
    2_208_988_800;

// Exclusive reference coverage boundary:
// June 28, 2027, 00:00 UTC.
pub const COVERAGE_END_MS: i64 =
    (EXPIRATION_NTP_SECONDS
        - NTP_TO_UNIX_SECONDS) * 1000;

// Effective MJD, TAI minus UTC seconds.
pub(super) const CORRECTIONS: &[(i64, i64)] = &[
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

// Historical reference coefficients.
pub(super) const HISTORICAL_CORRECTIONS: &[(i64, i64, i64, i64)] = &[
    (36_934, 1_417_818_000, 37_300, 1_296_000),
    (37_300, 1_422_818_000, 37_300, 1_296_000),
    (37_512, 1_372_818_000, 37_300, 1_296_000),
    (37_665, 1_845_858_000, 37_665, 1_123_200),
    (38_334, 1_945_858_000, 37_665, 1_123_200),
    (38_395, 3_240_130_000, 38_761, 1_296_000),
    (38_486, 3_340_130_000, 38_761, 1_296_000),
    (38_639, 3_440_130_000, 38_761, 1_296_000),
    (38_761, 3_540_130_000, 38_761, 1_296_000),
    (38_820, 3_640_130_000, 38_761, 1_296_000),
    (38_942, 3_740_130_000, 38_761, 1_296_000),
    (39_004, 3_840_130_000, 38_761, 1_296_000),
    (39_126, 4_313_170_000, 39_126, 2_592_000),
    (39_887, 4_213_170_000, 39_126, 2_592_000),
];
