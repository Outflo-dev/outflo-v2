// ==========================================================
// OUTFLŌ — RECEIVING
//
// File: receiving/src/stop.rs
// Scope: Authorized Stop participation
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
// Outflō — Receiving Stop
//
// ==========================================================

use std::io;
use std::path::Path;

use outflo::acceptance::accept_bytes;
use outflo::admission::admit_authorized;
use outflo::persistence::referenced::ReferenceLog;

use crate::{observe, population, record};
use crate::action::ActionReceipt;

pub fn participate(path: &Path, start: u64) -> io::Result<ActionReceipt> {
    let observed = observe::now()?;

    let mut persistence =
        ReferenceLog::open(path, record::MAX_BYTES)?;

    let occurrence = population::resolve(&mut persistence, start)?;

    if occurrence.closed.is_some() {
        return Err(io::Error::other("Occurrence already closed"));
    }

    if observed < occurrence.opened {
        return Err(io::Error::other(
            "Stop observation precedes Start"
        ));
    }

    let information = record::encode_stop(start, observed);

    let (identity, _, _) = admit_authorized(
        accept_bytes(&information),
        record::STOP_PROVENANCE,
        &[],
        &mut persistence,
    )?;

    Ok(ActionReceipt::new(identity, Some(start), observed, &information))
}
