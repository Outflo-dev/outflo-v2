// ==========================================================
// OUTFLŌ — RECEIVING
//
// File: receiving/src/record.rs
// Scope: Versioned binary representation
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
// Outflō — Receiving Record Representation
//
// ==========================================================

use std::io;

pub const MAX_BYTES: usize = 4096;

// Historical representation remains unchanged.
pub const START_PROVENANCE: &[u8] =
    b"receiving/start/v1; std::time::SystemTime; Unix milliseconds; i64 LE";

pub const STOP_PROVENANCE: &[u8] =
    b"receiving/stop/v1; start identity u64 LE; std::time::SystemTime; Unix milliseconds; i64 LE";

pub const CREATE_PROVENANCE: &[u8] =
    b"receiving/create/v2; Unix milliseconds i64 LE; truck reference ASCII 6 bytes";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    Start,
    Stop,
    Close,
}

impl Transition {
    pub fn provenance(self) -> &'static [u8] {
        match self {
            Self::Start =>
                b"receiving/start/v2; occurrence identity u64 LE; Unix milliseconds i64 LE",
            Self::Stop =>
                b"receiving/stop/v2; occurrence identity u64 LE; Unix milliseconds i64 LE",
            Self::Close =>
                b"receiving/close/v2; occurrence identity u64 LE; Unix milliseconds i64 LE",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Record {
    Start { observed: i64 },
    Stop { start: u64, observed: i64 },
    Create { observed: i64, reference: [u8; 6] },
    Activity {
        truck: u64,
        observed: i64,
        transition: Transition,
    },
}

impl Record {
    pub fn observed(self) -> i64 {
        match self {
            Self::Start { observed } |
            Self::Stop { observed, .. } |
            Self::Create { observed, .. } |
            Self::Activity { observed, .. } => observed,
        }
    }
}

fn validate_reference(reference: &[u8; 6]) -> io::Result<()> {
    if reference[3] != b'-' ||
        reference.iter().enumerate().any(
            |(index, byte)| index != 3 && !byte.is_ascii_digit()
        )
    {
        return Err(io::Error::other("Invalid truck reference"));
    }

    Ok(())
}

pub fn encode_create(
    reference: &str,
    observed: i64,
) -> io::Result<[u8; 14]> {
    let reference: [u8; 6] = reference.as_bytes()
        .try_into().map_err(io::Error::other)?;

    validate_reference(&reference)?;

    let mut bytes = [0; 14];
    bytes[..8].copy_from_slice(&observed.to_le_bytes());
    bytes[8..].copy_from_slice(&reference);

    Ok(bytes)
}

pub fn encode_stop(identity: u64, observed: i64) -> [u8; 16] {
    let mut bytes = [0; 16];
    bytes[..8].copy_from_slice(&identity.to_le_bytes());
    bytes[8..].copy_from_slice(&observed.to_le_bytes());
    bytes
}

pub fn decode(provenance: &[u8], bytes: &[u8])
    -> io::Result<Record>
{
    if provenance == START_PROVENANCE {
        return Ok(Record::Start {
            observed: i64::from_le_bytes(
                bytes.try_into().map_err(io::Error::other)?
            ),
        });
    }

    if provenance == CREATE_PROVENANCE {
        let bytes: [u8; 14] = bytes.try_into()
            .map_err(io::Error::other)?;

        let reference: [u8; 6] = bytes[8..].try_into()
            .map_err(io::Error::other)?;

        validate_reference(&reference)?;

        return Ok(Record::Create {
            observed: i64::from_le_bytes(
                bytes[..8].try_into().map_err(io::Error::other)?
            ),
            reference,
        });
    }

    let transition = [
        Transition::Start,
        Transition::Stop,
        Transition::Close,
    ].into_iter().find(|item| item.provenance() == provenance);

    if provenance != STOP_PROVENANCE && transition.is_none() {
        return Err(io::Error::other("Unknown Receiving record"));
    }

    let bytes: [u8; 16] = bytes.try_into()
        .map_err(io::Error::other)?;

    let truck = u64::from_le_bytes(
        bytes[..8].try_into().map_err(io::Error::other)?
    );

    let observed = i64::from_le_bytes(
        bytes[8..].try_into().map_err(io::Error::other)?
    );

    match transition {
        Some(transition) => Ok(Record::Activity {
            truck, observed, transition,
        }),
        None => Ok(Record::Stop {
            start: truck, observed,
        }),
    }
}
