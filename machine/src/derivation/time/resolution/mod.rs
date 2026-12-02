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
