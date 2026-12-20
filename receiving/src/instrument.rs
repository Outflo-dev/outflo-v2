// ==========================================================
// OUTFLŌ — RECEIVING
//
// File: receiving/src/instrument.rs
// Scope: Transient Machine-derived elapsed time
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
// Outflō — Receiving Instrument
//
// ==========================================================

use std::io;
use std::path::Path;

use serde::Serialize;

use outflo::persistence::referenced::ReferenceLog;
use outflo::derivation::time::interval::Interval;

use crate::{
    human,
    interval,
    observe,
    population,
    read,
    record,
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InstrumentView {
    identity: String,
    status: &'static str,
    start_coordinate: String,
    as_of_coordinate: String,
    elapsed: String,
    elapsed_outfloseconds: String,
    verification: &'static str,
}

pub fn execute(
    path: &Path,
    identity: u64,
) -> io::Result<()> {
    let mut persistence =
        ReferenceLog::open(path, record::MAX_BYTES)?;

    let occurrence =
        population::resolve(&mut persistence, identity)?;

    let (status, relationship) =
        if occurrence.closed.is_some() {
            let completed =
                interval::compose(identity, occurrence)?;

            ("COMPLETED", completed.interval)
        } else {
            let opening = read::resolve(occurrence.opened)?;
            let now = read::resolve(observe::now()?)?;

            let relationship = Interval::new(opening, now)
                .map_err(|error| {
                    io::Error::other(format!("{error:?}"))
                })?;

            ("OPEN", relationship)
        };

    let duration = relationship.duration();

    let view = InstrumentView {
        identity: identity.to_string(),
        status,
        start_coordinate:
            relationship.start().coordinate().to_string(),
        as_of_coordinate:
            relationship.end().coordinate().to_string(),
        elapsed: human::duration_text(duration)?,
        elapsed_outfloseconds:
            duration.outfloseconds().to_string(),
        verification: "Match",
    };

    serde_json::to_writer(
        io::stdout().lock(),
        &view,
    ).map_err(io::Error::other)?;

    println!();

    Ok(())
}
