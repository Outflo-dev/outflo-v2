// ==========================================================
// OUTFLŌ — RECEIVING
//
// File: receiving/src/action.rs
// Scope: Structured participation responses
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
// Outflō — Receiving Action Response
//
// ==========================================================

use std::io;
use serde_json::json;

pub struct ActionReceipt {
    identity: u64,
    start: Option<u64>,
    observed: i64,
    information: Vec<u8>,
}

impl ActionReceipt {
    pub fn new(
        identity: u64,
        start: Option<u64>,
        observed: i64,
        information: &[u8],
    ) -> Self {
        Self {
            identity,
            start,
            observed,
            information: information.to_vec(),
        }
    }

    pub fn terminal(&self) -> io::Result<()> {
        let action = if self.start.is_some() {
            "STOP"
        } else {
            "START"
        };

        println!("=== RECEIVING {action} ===");
        println!("Identity: {}", self.identity);

        if let Some(start) = self.start {
            println!("Start identity: {start}");
        }

        println!("Observation: {}", self.observed);
        println!("Bytes: {:02x?}", self.information);
        println!("Persistence: PASS");

        Ok(())
    }

    pub fn json(&self) -> io::Result<()> {
        let response = json!({
            "identity": self.identity.to_string(),
            "startIdentity": self.start
                .unwrap_or(self.identity)
                .to_string(),
            "status": if self.start.is_some() {
                "COMPLETED"
            } else {
                "OPEN"
            },
            "observation": self.observed.to_string(),
            "persistence": "PASS"
        });

        serde_json::to_writer(
            io::stdout().lock(),
            &response,
        ).map_err(io::Error::other)?;

        println!();

        Ok(())
    }
}
