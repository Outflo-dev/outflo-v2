// OUTFLŌ — THE MACHINE
// Owner: Temporal resolution

pub mod utc_tai;
pub mod unix;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionError {
    BeforeSupportedHistory,
    BeyondConfirmedCoverage,
    OutsideAbstractTime,
}

pub mod tai;

pub mod utc;

#[cfg(feature = "human-calendar")]
pub mod calendar;

#[cfg(feature = "human-civil")]
pub mod civil;

#[cfg(feature = "human-localization")]
pub mod localization;
