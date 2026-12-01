// ==========================================================
// OUTFLŌ — THE MACHINE
// ==========================================================
//
// Component: ACCEPTANCE
// File: machine/src/acceptance/mod.rs
// Scope: Native binary acceptance — Bit Zero
//
// PROVENANCE
// Stamped UTC:
//   2026-11-23T01:59:06.785Z
//
// Outflō Temporal Coordinate:
//   849383833966556957895183865953
//
// Reference:
//   1958-01-01 00:00:00 TAI
//
// Source:
//   Outflō Clock Definition v1
//   System UTC observation, millisecond resolution
//
// OWNERSHIP
// Outflō — Acceptance
//
// ==========================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcceptanceError {
    InvalidBit(u8),
}

pub fn accept_bit(bit: u8) -> Result<u8, AcceptanceError> {
    match bit {
        0 | 1 => Ok(bit),
        _ => Err(AcceptanceError::InvalidBit(bit)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_zero() {
        assert_eq!(accept_bit(0), Ok(0));
    }

    #[test]
    fn accepts_one_without_admission() {
        assert_eq!(accept_bit(1), Ok(1));
    }

    #[test]
    fn rejects_invalid_bit_values() {
        assert_eq!(accept_bit(2), Err(AcceptanceError::InvalidBit(2)));
    }
}

/// A read-only view of accepted binary information.
/// The source retains ownership of its memory.
#[derive(Debug, Clone, Copy)]
pub struct AcceptedBytes<'a> {
    bytes: &'a [u8],
}

impl<'a> AcceptedBytes<'a> {
    pub fn as_bytes(&self) -> &'a [u8] {
        self.bytes
    }
}

pub fn accept_bytes(bytes: &[u8]) -> AcceptedBytes<'_> {
    AcceptedBytes { bytes }
}

#[cfg(test)]
mod binary_tests {
    use super::accept_bytes;

    #[test]
    fn accepts_empty_input() {
        let accepted = accept_bytes(&[]);
        assert!(accepted.as_bytes().is_empty());
    }

    #[test]
    fn preserves_binary_input_without_copying() {
        let source = [0u8, 1u8, 0b10110101u8, 255u8];

        let accepted = accept_bytes(&source);

        assert_eq!(accepted.as_bytes(), &source);
        assert_eq!(accepted.as_bytes().as_ptr(), source.as_ptr());
    }
}
