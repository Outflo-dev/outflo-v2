// OUTFLŌ — RECEIVING
// Owner: Record recovery and verified resolution

use std::io;
use std::path::Path;

use outflo::persistence::referenced::ReferenceLog;
use outflo::diagnostics::time::observe_unix_resolution;
use outflo::derivation::time::Instant;
use outflo::verification::{
    Verdict,
    time::verify_unix_coordinate,
};

use crate::record::{self, Record};

pub fn recover(
    persistence: &mut ReferenceLog,
    identity: u64,
) -> io::Result<(Record, Vec<u8>)> {
    let (provenance, information) = persistence
        .read_indexed(identity, record::MAX_BYTES)?
        .ok_or_else(|| io::Error::other("Record not found"))?;

    let decoded = record::decode(&provenance, &information)?;

    Ok((decoded, information))
}

pub fn resolve(observed: i64) -> io::Result<Instant> {
    let (resolved, _) = observe_unix_resolution(observed);

    let instant = resolved.map_err(|error| {
        io::Error::other(format!("{error:?}"))
    })?;

    if verify_unix_coordinate(observed, instant) != Verdict::Match {
        return Err(io::Error::other(
            "Temporal verification failed"
        ));
    }

    Ok(instant)
}

pub fn execute(path: &Path, identity: u64) -> io::Result<()> {
    let mut persistence =
        ReferenceLog::open(path, record::MAX_BYTES)?;

    let (decoded, information) =
        recover(&mut persistence, identity)?;

    let observed = decoded.observed();
    let instant = resolve(observed)?;

    println!("=== RECEIVING RECORD ===");
    println!("Identity: {identity}");
    println!("Record: {decoded:?}");
    println!("Recovered observation: {observed}");
    println!("Recovered bytes: {information:02x?}");
    println!("Outflō coordinate: {}", instant.coordinate());
    println!("Verification: Match");

    Ok(())
}
