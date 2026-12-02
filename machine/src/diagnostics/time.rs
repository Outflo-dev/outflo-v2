// OUTFLŌ — THE MACHINE
// Owner: Temporal Diagnostics
//
// Observe mathematical execution.
// No canonical writes.

use super::{
    ProcessResources,
    process_resources,
};

use crate::derivation::time::Instant;
use crate::derivation::time::resolution::ResolutionError;

use crate::derivation::time::resolution::unix::{
    resolve_unix_milliseconds,
    resolve_abstract_time_to_unix_milliseconds,
};

use std::time::{
    Duration,
    Instant as MonotonicInstant,
};

#[derive(Debug)]
pub struct ResolutionDiagnostics {
    pub elapsed: Duration,
    pub total_elapsed: Duration,
    pub resources_before: ProcessResources,
    pub resources_after: ProcessResources,
}

impl ResolutionDiagnostics {
    pub fn cpu_elapsed(&self) -> Option<Duration> {
        self.resources_after.cpu_time?
            .checked_sub(self.resources_before.cpu_time?)
    }
}

fn observe<T>(
    operation: impl FnOnce() -> T,
) -> (T, ResolutionDiagnostics) {
    let total_start = MonotonicInstant::now();

    let resources_before = process_resources();

    let start = MonotonicInstant::now();
    let result = operation();
    let elapsed = start.elapsed();

    let resources_after = process_resources();

    let report = ResolutionDiagnostics {
        elapsed,
        total_elapsed: total_start.elapsed(),
        resources_before,
        resources_after,
    };

    (result, report)
}

pub fn observe_unix_resolution(
    unix_ms: i64,
) -> (
    Result<Instant, ResolutionError>,
    ResolutionDiagnostics,
) {
    observe(|| resolve_unix_milliseconds(unix_ms))
}

pub fn observe_unix_recovery(
    instant: Instant,
) -> (
    Result<Option<i64>, ResolutionError>,
    ResolutionDiagnostics,
) {
    observe(|| {
        resolve_abstract_time_to_unix_milliseconds(
            instant
        )
    })
}
