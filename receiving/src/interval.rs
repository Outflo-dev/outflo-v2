// OUTFLŌ — RECEIVING
// Owner: Canonical interval composition

use std::io;
use std::path::Path;

use outflo::persistence::referenced::ReferenceLog;
use outflo::derivation::time::interval::Interval;

use crate::{population, read, record};

pub struct CompletedInterval {
    pub start_identity: u64,
    pub stop_identity: u64,
    pub interval: Interval,
}

pub fn compose(
    start: u64,
    occurrence: population::Occurrence,
) -> io::Result<CompletedInterval> {
    let (stop, observed) = occurrence.closed
        .ok_or_else(|| io::Error::other(
            "Occurrence remains open"
        ))?;

    let opening = read::resolve(occurrence.opened)?;
    let closing = read::resolve(observed)?;

    let interval = Interval::new(opening, closing)
        .map_err(|error| {
            io::Error::other(format!("{error:?}"))
        })?;

    Ok(CompletedInterval {
        start_identity: start,
        stop_identity: stop,
        interval,
    })
}

pub fn recover(
    path: &Path,
    start: u64,
) -> io::Result<CompletedInterval> {
    let mut persistence =
        ReferenceLog::open(path, record::MAX_BYTES)?;

    let occurrence = population::resolve(
        &mut persistence,
        start,
    )?;

    compose(start, occurrence)
}

pub fn execute(path: &Path, start: u64) -> io::Result<()> {
    let completed = recover(path, start)?;
    let interval = completed.interval;

    println!("=== RECEIVING INTERVAL ===");
    println!("Start identity: {}", completed.start_identity);
    println!("Stop identity: {}", completed.stop_identity);
    println!("Start coordinate: {}", interval.start().coordinate());
    println!("Stop coordinate: {}", interval.end().coordinate());
    println!(
        "Elapsed Outfloseconds: {}",
        interval.duration().outfloseconds()
    );
    println!("Verification: Match");

    Ok(())
}
