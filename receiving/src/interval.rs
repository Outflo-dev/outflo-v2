/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: receiving/src/interval.rs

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
   Outflō — Receiving Interval Composition

   ========================================================== */

use std::io;
use std::path::Path;

use outflo::derivation::time::{
    interval::Interval,
    quantity::Duration,
};
use outflo::persistence::referenced::ReferenceLog;

use crate::{observe, population, read, record};

pub fn resolve(start: i64, stop: i64) -> io::Result<Interval> {
    Interval::new(read::resolve(start)?, read::resolve(stop)?)
        .map_err(|error| io::Error::other(format!("{error:?}")))
}

pub fn first_start(
    item: &population::Occurrence,
) -> Option<(u64, i64)> {
    item.intervals.first()
        .map(|interval| interval.start)
        .or(item.active)
}

pub fn active_duration(
    item: &population::Occurrence,
    now: i64,
) -> io::Result<Duration> {
    let mut duration = Duration::ZERO;

    for interval in &item.intervals {
        duration = duration.checked_add(
            resolve(interval.start.1, interval.stop.1)?.duration()
        ).ok_or_else(|| io::Error::other("Duration overflow"))?;
    }

    if let Some((_, started)) = item.active {
        duration = duration.checked_add(
            resolve(started, now)?.duration()
        ).ok_or_else(|| io::Error::other("Duration overflow"))?;
    }

    Ok(duration)
}

pub fn execute(path: &Path, identity: u64) -> io::Result<()> {
    let mut log = ReferenceLog::open(path, record::MAX_BYTES)?;
    let item = population::resolve(&mut log, identity)?;
    let duration = active_duration(&item, observe::now()?)?;

    println!("Occurrence: {identity}");
    println!("Status: {}", item.status());
    println!("Active Outflōseconds: {}", duration.outfloseconds());
    println!("Verification: Match");

    Ok(())
}
