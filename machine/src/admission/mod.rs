// OUTFLŌ — THE MACHINE
// Owner: Admission

use crate::acceptance::AcceptedBytes;
use crate::emission::Emission;
use crate::persistence::binary::BinaryPersistence;
use std::io;

/// Admit information already authorized by the caller.
/// Returns identity only after successful persistence.
pub fn admit_authorized(
    accepted: AcceptedBytes<'_>,
    provenance: &[u8],
    persistence: &mut BinaryPersistence,
) -> io::Result<u64> {
    let identity = persistence.next_identity()?;

    let emission = Emission::new(
        identity,
        provenance,
        accepted.as_bytes(),
    );

    persistence.persist(&emission)?;

    Ok(identity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acceptance::accept_bytes;
    use std::fs;

    #[test]
    fn admits_and_preserves_exact_binary_information() {
        let path = std::env::temp_dir().join(
            format!("outflo-admission-{}.bin", std::process::id())
        );

        let mut persistence =
            BinaryPersistence::create(&path).unwrap();

        let source = [0x00, 0xFF, 0x80, 0xAA];

        let first = admit_authorized(
            accept_bytes(&source),
            b"earth",
            &mut persistence,
        ).unwrap();

        let second = admit_authorized(
            accept_bytes(&[0x55, 0x00]),
            b"machine",
            &mut persistence,
        ).unwrap();

        assert_eq!(first, 1);
        assert_eq!(second, 2);

        drop(persistence);

        // Independent file readback.
        let recovered = fs::read(&path).unwrap();

        let expected: &[u8] = &[
            // Emission 1
            1, 0, 0, 0, 0, 0, 0, 0,
            5, 0, 0, 0,
            4, 0, 0, 0,
            b'e', b'a', b'r', b't', b'h',
            0x00, 0xFF, 0x80, 0xAA,

            // Emission 2
            2, 0, 0, 0, 0, 0, 0, 0,
            7, 0, 0, 0,
            2, 0, 0, 0,
            b'm', b'a', b'c', b'h', b'i', b'n', b'e',
            0x55, 0x00,
        ];

        assert_eq!(recovered.as_slice(), expected);
        assert_eq!(recovered.len(), 50);

        // Existing persistence cannot be overwritten.
        assert!(BinaryPersistence::create(&path).is_err());

        fs::remove_file(&path).unwrap();
    }
}
