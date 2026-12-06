// OUTFLŌ — THE MACHINE
// Owner: Diagnostics
//
// Observation without canonical persistence.

mod resources;

pub use resources::{
    process_resources,
    ProcessResources,
};

use crate::acceptance::accept_bytes;
use crate::admission::admit_authorized;
use crate::persistence::referenced::ReferenceLog;

use std::io;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct AdmissionDiagnostics {
    pub information_bytes: usize,
    pub provenance_bytes: usize,

    pub acceptance_elapsed: Duration,
    pub admission_elapsed: Duration,
    pub total_elapsed: Duration,

    pub storage_before: Option<u64>,
    pub storage_after: Option<u64>,

    pub resources_before: ProcessResources,
    pub resources_after: ProcessResources,
}

impl AdmissionDiagnostics {
    pub fn logical_bytes_added(&self) -> Option<u64> {
        self.storage_after?
            .checked_sub(self.storage_before?)
    }

    pub fn cpu_elapsed(&self) -> Option<Duration> {
        self.resources_after.cpu_time?
            .checked_sub(self.resources_before.cpu_time?)
    }
}

/// Observe the existing authorized Admission operation.
///
/// Diagnostic observations remain in memory.
/// Unavailable measurements do not change the Admission result.
pub fn observe_admission(
    information: &[u8],
    provenance: &[u8],
    persistence: &mut ReferenceLog,
) -> (io::Result<u64>, AdmissionDiagnostics) {
    let total_start = Instant::now();

    let resources_before = process_resources();
    let storage_before = persistence.logical_len().ok();

    let acceptance_start = Instant::now();

    let accepted = accept_bytes(information);

    let acceptance_elapsed = acceptance_start.elapsed();

    let admission_start = Instant::now();

    let result = admit_authorized(
        accepted,
        provenance,
        &[],
        persistence,
    ).map(|(identity, _, _)| identity);

    let admission_elapsed = admission_start.elapsed();

    let storage_after = persistence.logical_len().ok();
    let resources_after = process_resources();

    let diagnostics = AdmissionDiagnostics {
        information_bytes: information.len(),
        provenance_bytes: provenance.len(),

        acceptance_elapsed,
        admission_elapsed,
        total_elapsed: total_start.elapsed(),

        storage_before,
        storage_after,

        resources_before,
        resources_after,
    };

    (result, diagnostics)
}

pub mod time;

pub mod redundancy;
