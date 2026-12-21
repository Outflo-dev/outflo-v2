// ==========================================================
// OUTFLŌ — RECEIVING
//
// File: receiving/src/action.rs
// Scope: Authorized action and immediate emission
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
// Outflō — Receiving Participation
//
// ==========================================================

use std::io;
use std::path::Path;

use serde::Serialize;

use outflo::acceptance::accept_bytes;
use outflo::admission::admit_authorized;
use outflo::persistence::referenced::ReferenceLog;

use crate::{emission, observe, population, record};
use crate::record::Transition;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionReceipt {
    pub identity: String,
    pub occurrence_identity: String,
    pub status: &'static str,
    pub observation: String,
    pub persistence: &'static str,
    pub truck_emission: Option<emission::TruckEmission>,
}

impl ActionReceipt {
    pub fn json(&self) -> io::Result<()> {
        serde_json::to_writer(io::stdout().lock(), self)
            .map_err(io::Error::other)?;
        println!();
        Ok(())
    }

    pub fn terminal(&self) -> io::Result<()> {
        self.json()
    }
}

pub fn participate(
    path: &Path,
    truck: u64,
    transition: Transition,
) -> io::Result<ActionReceipt> {
    let mut log = ReferenceLog::open(path, record::MAX_BYTES)?;
    let mut occurrence = population::resolve(&mut log, truck)?;

    let observed = observe::now()?;
    let identity = log.next_identity()?;

    // The same transition owner governs admission and replay.
    occurrence.apply(identity, observed, transition)?;

    let information = record::encode_stop(truck, observed);

    let provenance = if occurrence.legacy() {
        record::STOP_PROVENANCE
    } else {
        transition.provenance()
    };

    let (admitted, _, _) = admit_authorized(
        accept_bytes(&information),
        provenance,
        &[],
        &mut log,
    )?;

    if admitted != identity {
        return Err(io::Error::other("Admission identity mismatch"));
    }

    let truck_emission = if transition == Transition::Close {
        Some(emission::compose(truck, &occurrence)?)
    } else {
        None
    };

    Ok(ActionReceipt {
        identity: admitted.to_string(),
        occurrence_identity: truck.to_string(),
        status: occurrence.status(),
        observation: observed.to_string(),
        persistence: "PASS",
        truck_emission,
    })
}
