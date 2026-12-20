// ==========================================================
// OUTFLŌ — RECEIVING
//
// File: receiving/src/start.rs
// Scope: Authorized Start participation
//
// PROVENANCE
// Stamped UTC:
//   2026-12-20T16:27:38.998Z
//
// Outflō Temporal Coordinate:
//   850315582662130937257392735526
//
// Reference:
//   1958-01-01 00:00:00 TAI
//
// Source:
//   Outflō Clock Definition v1
//   System UTC observation, millisecond resolution
//   Rust Machine — verified source-stamping batch
//
// OWNERSHIP
// Outflō — Receiving Start
//
// ==========================================================

use std::io;
use std::path::Path;

use outflo::acceptance::accept_bytes;
use outflo::admission::admit_authorized;
use outflo::persistence::referenced::ReferenceLog;

use crate::{observe, record};
use crate::action::ActionReceipt;

pub fn participate(path: &Path) -> io::Result<ActionReceipt> {
    let observed = observe::now()?;
    let information = record::encode_start(observed);

    let mut persistence =
        match ReferenceLog::open(path, record::MAX_BYTES) {
            Ok(log) => log,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                ReferenceLog::create(path)?
            }
            Err(error) => return Err(error),
        };

    let (identity, _, _) = admit_authorized(
        accept_bytes(&information),
        record::START_PROVENANCE,
        &[],
        &mut persistence,
    )?;

    Ok(ActionReceipt::new(identity, None, observed, &information))
}
