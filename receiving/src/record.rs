// OUTFLŌ — RECEIVING
// Owner: Record representation

use std::io;

pub const START_PROVENANCE: &[u8] =
    b"receiving/start/v1; std::time::SystemTime; Unix milliseconds; i64 LE";

pub const STOP_PROVENANCE: &[u8] =
    b"receiving/stop/v1; start identity u64 LE; std::time::SystemTime; Unix milliseconds; i64 LE";

pub const MAX_BYTES: usize = 4096;

#[derive(Debug, Clone, Copy)]
pub enum Record {
    Start { observed: i64 },
    Stop { start: u64, observed: i64 },
}

impl Record {
    pub fn observed(self) -> i64 {
        match self {
            Self::Start { observed } |
            Self::Stop { observed, .. } => observed,
        }
    }
}

pub fn encode_start(observed: i64) -> [u8; 8] {
    observed.to_le_bytes()
}

pub fn encode_stop(start: u64, observed: i64) -> [u8; 16] {
    let mut bytes = [0u8; 16];

    bytes[..8].copy_from_slice(&start.to_le_bytes());
    bytes[8..].copy_from_slice(&observed.to_le_bytes());

    bytes
}

pub fn decode(
    provenance: &[u8],
    information: &[u8],
) -> io::Result<Record> {
    if provenance == START_PROVENANCE {
        let bytes: [u8; 8] = information.try_into()
            .map_err(io::Error::other)?;

        return Ok(Record::Start {
            observed: i64::from_le_bytes(bytes),
        });
    }

    if provenance == STOP_PROVENANCE {
        let bytes: [u8; 16] = information.try_into()
            .map_err(io::Error::other)?;

        let start = u64::from_le_bytes(
            bytes[..8].try_into().map_err(io::Error::other)?
        );

        let observed = i64::from_le_bytes(
            bytes[8..].try_into().map_err(io::Error::other)?
        );

        return Ok(Record::Stop { start, observed });
    }

    Err(io::Error::other("Unknown Receiving record"))
}
