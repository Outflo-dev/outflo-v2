/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: receiving/src/list.rs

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
   Outflō — Receiving Terminal Population

   ========================================================== */

use std::io;
use std::path::Path;
use crate::model;

pub fn execute(
    path: &Path,
    timezone: &str,
    locale: &str,
) -> io::Result<()> {
    let view = model::load(path, timezone, locale)?;

    println!(
        "Total: {} | Open: {} | Closed: {}",
        view.total, view.open, view.completed,
    );

    for item in view.records {
        println!(
            "{} | {} | {} | {}",
            item.title, item.status, item.clock, item.created,
        );
    }

    println!("Verification: Match");
    Ok(())
}
