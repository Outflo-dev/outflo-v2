// ==========================================================
// OUTFLŌ — RECEIVING
//
// File: receiving/src/create.rs
// Scope: Independent truck creation
//
// PROVENANCE
// Stamped UTC:
//   2026-12-20T23:49:09.048Z
//
// Outflō Temporal Coordinate:
//   850325931919180588456442501584
//
// Reference:
//   1958-01-01 00:00:00 TAI
//
// Source:
//   Outflō Clock Definition v1
//   Rust Machine — verified source observation
//
// OWNERSHIP
// Outflō — Receiving Create
//
// ==========================================================

use std::io;
use std::path::Path;

use outflo::acceptance::accept_bytes;
use outflo::admission::admit_authorized;
use outflo::persistence::referenced::ReferenceLog;

use crate::{observe, record, action::ActionReceipt};

pub fn participate(
    path: &Path,
    reference: &str,
) -> io::Result<ActionReceipt> {
    let observed = observe::now()?;
    let information = record::encode_create(reference, observed)?;

    let mut log = match ReferenceLog::open(path, record::MAX_BYTES) {
        Ok(log) => log,
        Err(error) if error.kind() == io::ErrorKind::NotFound =>
            ReferenceLog::create(path)?,
        Err(error) => return Err(error),
    };

    let (identity, _, _) = admit_authorized(
        accept_bytes(&information),
        record::CREATE_PROVENANCE,
        &[],
        &mut log,
    )?;

    Ok(ActionReceipt {
        identity: identity.to_string(),
        occurrence_identity: identity.to_string(),
        status: "READY",
        observation: observed.to_string(),
        persistence: "PASS",
        truck_emission: None,
    })
}
