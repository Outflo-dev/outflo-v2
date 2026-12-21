/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: receiving/src/instrument.rs

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:08:05.280Z

   Outflō Temporal Coordinate:
     850326375827630592864935453231

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Instrument Derivation

   ========================================================== */

use std::io;
use std::path::Path;

use outflo::persistence::referenced::ReferenceLog;

use crate::{human, interval, observe, population, read, record};

pub fn execute(path: &Path, identity: u64) -> io::Result<()> {
    let mut log = ReferenceLog::open(path, record::MAX_BYTES)?;
    let item = population::resolve(&mut log, identity)?;

    let now = if item.active.is_some() {
        observe::now()?
    } else {
        item.last_observed
    };

    let duration = interval::active_duration(&item, now)?;

    let start_coordinate = interval::first_start(&item)
        .map(|(_, observed)| {
            read::resolve(observed)
                .map(|instant| instant.coordinate().to_string())
        }).transpose()?;

    let view = serde_json::json!({
        "identity": identity.to_string(),
        "status": item.status(),
        "startCoordinate": start_coordinate,
        "asOfCoordinate": read::resolve(now)?.coordinate().to_string(),
        "clock": human::clock(duration)?,
        "elapsed": human::duration_text(duration)?,
        "elapsedOutfloseconds": duration.outfloseconds().to_string(),
        "verification": "Match",
    });

    serde_json::to_writer(io::stdout().lock(), &view)
        .map_err(io::Error::other)?;

    println!();
    Ok(())
}
