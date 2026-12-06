// OUTFLŌ — THE MACHINE
// Owner: Admission

use crate::acceptance::AcceptedBytes;
use crate::emission::Emission;
use std::io;

/// Admit information already authorized by the caller.
/// Returns identity only after successful persistence.
pub fn admit_authorized(
    accepted: AcceptedBytes<'_>,
    provenance: &[u8],
    parts: &[&[u8]],
    persistence: &mut crate::persistence::referenced::ReferenceLog,
) -> io::Result<(u64, usize, usize)> {
    let identity = persistence.next_identity()?;
    let emission = Emission::new(
        identity,
        provenance,
        accepted.as_bytes(),
    );

    let (count, repeated) = persistence.persist(&emission, parts)?;

    Ok((identity, count, repeated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::referenced::ReferenceLog;
    use crate::acceptance::accept_bytes;
    use std::fs;

    #[test]
    fn admits_and_preserves_exact_binary_information() {
        let path = std::env::temp_dir().join(
            format!("outflo-admission-{}.bin", std::process::id())
        );

        let mut persistence =
            ReferenceLog::create(&path).unwrap();

        let source = [0x00, 0xFF, 0x80, 0xAA];

        let first = admit_authorized(
            accept_bytes(&source),
            b"earth",
            &[],
            &mut persistence,
        ).unwrap().0;

        let second = admit_authorized(
            accept_bytes(&[0x55, 0x00]),
            b"machine",
            &[],
            &mut persistence,
        ).unwrap().0;

        assert_eq!(first, 1);
        assert_eq!(second, 2);

        drop(persistence);

        // Independent file readback.
        let recovered = fs::read(&path).unwrap();

        assert_eq!(&recovered[..4], b"OFL2");
        assert_eq!(recovered.len(), 80);

        let first = crate::persistence::referenced::read_emission(
            &path, 1, 1024
        ).unwrap().unwrap();

        let second = crate::persistence::referenced::read_emission(
            &path, 2, 1024
        ).unwrap().unwrap();

        assert_eq!(first.0, b"earth");
        assert_eq!(first.1, source);
        assert_eq!(second.0, b"machine");
        assert_eq!(second.1, [0x55, 0x00]);

        // Existing persistence cannot be overwritten.
        assert!(ReferenceLog::create(&path).is_err());

        fs::remove_file(&path).unwrap();
    }
}

