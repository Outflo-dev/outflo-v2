/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: receiving/src/emission.rs

   PROVENANCE
   Stamped UTC:
     2026-12-20T23:59:18.752Z

   Outflō Temporal Coordinate:
     850326170121200599763883047697

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Truck Emission

   ========================================================== */

use std::io;

use serde::{Serialize, Deserialize};

use crate::population::Occurrence;

#[derive(Serialize, Deserialize, PartialEq, Eq)]
pub struct TruckEmission {
    pub identity: String,
    pub information: Vec<u8>,
}

pub fn compose(
    occurrence_identity: u64,
    occurrence: &Occurrence,
) -> io::Result<TruckEmission> {
    if occurrence.legacy() {
        return Err(io::Error::other(
            "Legacy record has no finalized truck emission"
        ));
    }

    let (identity, _) = occurrence.closed
        .ok_or_else(|| io::Error::other("Truck remains open"))?;

    let count = u64::try_from(occurrence.events.len())
        .map_err(io::Error::other)?;

    // Versioned binary envelope containing the immutable
    // occurrence identity and its ordered admission references.
    let mut information = b"receiving/truck/closed/v1\0".to_vec();

    information.extend_from_slice(&occurrence_identity.to_le_bytes());
    information.extend_from_slice(&identity.to_le_bytes());
    information.extend_from_slice(&count.to_le_bytes());

    for event in &occurrence.events {
        information.extend_from_slice(&event.to_le_bytes());
    }

    Ok(TruckEmission {
        identity: identity.to_string(),
        information,
    })
}

pub fn verify(
    path: &std::path::Path,
    input: &std::path::Path,
) -> io::Result<()> {
    use std::collections::BTreeMap;
    use outflo::persistence::referenced::ReferenceLog;
    use crate::{population, record};

    let actual: Vec<TruckEmission> =
        serde_json::from_reader(std::fs::File::open(input)?)
            .map_err(io::Error::other)?;

    let mut log = ReferenceLog::open(path, record::MAX_BYTES)?;
    let population = population::collect(&mut log)?;

    let mut expected = BTreeMap::new();

    for (identity, occurrence) in population {
        if !occurrence.legacy() && occurrence.closed.is_some() {
            let emission = compose(identity, &occurrence)?;
            expected.insert(emission.identity, emission.information);
        }
    }

    let count = actual.len();

    let recovered: BTreeMap<_, _> = actual.into_iter()
        .map(|emission| (emission.identity, emission.information))
        .collect();

    if recovered.len() != count || recovered != expected {
        return Err(io::Error::other(
            "Finalized truck emission verification failed"
        ));
    }

    println!("{}", serde_json::json!({
        "count": count,
        "verification": "Match",
    }));

    Ok(())
}
