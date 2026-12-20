/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: receiving/src/transfer.rs
   Scope: Lossless transport of admitted Machine emissions

   PROVENANCE

   Stamped UTC:
     2026-12-20T18:23:03.937Z

   Outflō Temporal Coordinate:
     850318288129797633036551192679

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Receiving Emission Transfer

   ========================================================== */

use std::io;
use std::fs::File;
use std::path::Path;

use serde::{Deserialize, Serialize};

use outflo::acceptance::accept_bytes;
use outflo::admission::admit_authorized;
use outflo::persistence::referenced::ReferenceLog;

use crate::record;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct PreservedEmission {
    identity: String,
    provenance: Vec<u8>,
    information: Vec<u8>,
}

fn recover(
    path: &Path,
) -> io::Result<Vec<PreservedEmission>> {
    let mut log =
        ReferenceLog::open(path, record::MAX_BYTES)?;

    let next = log.next_identity()?;
    let mut emissions = Vec::new();

    for identity in 1..next {
        let (provenance, information) = log
            .read_indexed(identity, record::MAX_BYTES)?
            .ok_or_else(|| {
                io::Error::other("Emission missing")
            })?;

        emissions.push(PreservedEmission {
            identity: identity.to_string(),
            provenance,
            information,
        });
    }

    Ok(emissions)
}

pub fn export(path: &Path) -> io::Result<()> {
    let emissions = recover(path)?;

    serde_json::to_writer(
        io::stdout().lock(),
        &emissions,
    ).map_err(io::Error::other)?;

    println!();

    Ok(())
}

/// Reconstruct previously admitted information into
/// independent, temporary Machine execution workspace.
pub fn restore(
    path: &Path,
    input: &Path,
) -> io::Result<()> {
    let emissions: Vec<PreservedEmission> =
        serde_json::from_reader(File::open(input)?)
            .map_err(io::Error::other)?;

    for (index, emission) in emissions.iter().enumerate() {
        let identity = u64::try_from(index)
            .map_err(io::Error::other)?
            .checked_add(1)
            .ok_or_else(|| {
                io::Error::other("Identity overflow")
            })?;

        if emission.identity != identity.to_string() {
            return Err(io::Error::other(
                "Invalid emission sequence"
            ));
        }

        if emission.provenance.len() > record::MAX_BYTES
            || emission.information.len() > record::MAX_BYTES
        {
            return Err(io::Error::other(
                "Emission exceeds recovery limit"
            ));
        }
    }

    let mut log = ReferenceLog::create(path)?;

    for emission in &emissions {
        let (identity, _, _) = admit_authorized(
            accept_bytes(&emission.information),
            &emission.provenance,
            &[],
            &mut log,
        )?;

        if identity.to_string() != emission.identity {
            return Err(io::Error::other(
                "Restored identity mismatch"
            ));
        }
    }

    drop(log);

    if recover(path)? != emissions {
        return Err(io::Error::other(
            "Restored emission mismatch"
        ));
    }

    let result = serde_json::json!({
        "count": emissions.len(),
        "verification": "Match"
    });

    serde_json::to_writer(
        io::stdout().lock(),
        &result,
    ).map_err(io::Error::other)?;

    println!();

    Ok(())
}
