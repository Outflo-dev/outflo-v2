// OUTFLŌ — THE MACHINE
// Owner: Temporal Derivation

mod abstract_time;

pub use abstract_time::{
    Instant,
    SPAN_SI_SECONDS,
    COORDINATE_CAPACITY,
    REFERENCE_TAI,
    quantum,
    resolve_si_nanoseconds,
};

pub mod resolution;

mod scale;

pub mod quantity;

pub mod interval;

pub mod recurrence;
