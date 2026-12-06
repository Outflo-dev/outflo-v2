const POLYNOMIAL: u64 = 0x42F0E1EBA9EA3693;

const fn table() -> [u64; 256] {
    let mut result = [0u64; 256];
    let mut i = 0;

    while i < 256 {
        let mut value = (i as u64) << 56;
        let mut bit = 0;

        while bit < 8 {
            value = if value & (1u64 << 63) != 0 {
                (value << 1) ^ POLYNOMIAL
            } else {
                value << 1
            };
            bit += 1;
        }

        result[i] = value;
        i += 1;
    }

    result
}

const TABLE: [u64; 256] = table();

pub(super) fn update(mut state: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        let index = ((state >> 56) as u8 ^ byte) as usize;
        state = (state << 8) ^ TABLE[index];
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_standard_reference() {
        assert_eq!(update(0, b""), 0);
        assert_eq!(
            update(0, b"123456789"),
            0x6C40DF5F0B497347
        );
    }

    #[test]
    fn preserves_incremental_computation() {
        let bytes = b"Outflo integrity";

        for split in 0..=bytes.len() {
            assert_eq!(
                update(update(0, &bytes[..split]), &bytes[split..]),
                update(0, bytes)
            );
        }
    }

    #[test]
    fn detects_every_individual_bit_change() {
        let original = *b"Outflo integrity";
        let expected = update(0, &original);

        for bit in 0..original.len() * 8 {
            let mut changed = original;
            changed[bit / 8] ^= 1u8 << (bit % 8);

            assert_ne!(update(0, &changed), expected);
        }
    }
}

pub(super) fn emission(
    identity: u64,
    provenance: &[u8],
    information: &[u8],
) -> u64 {
    let state = header(
        identity, provenance.len(), information.len()
    );
    let state = update(state, provenance);

    update(state, information)
}


pub(super) fn header(
    identity: u64,
    plen: usize,
    ilen: usize,
) -> u64 {
    let state = update(0, &identity.to_le_bytes());
    let state = update(state, &(plen as u64).to_le_bytes());
    update(state, &(ilen as u64).to_le_bytes())
}

pub(super) fn read_update(
    reader: &mut impl std::io::Read,
    mut state: u64,
    mut remaining: usize,
) -> std::io::Result<u64> {
    let mut buffer = [0u8; 8192];

    while remaining > 0 {
        let count = remaining.min(buffer.len());
        reader.read_exact(&mut buffer[..count])?;
        state = update(state, &buffer[..count]);
        remaining -= count;
    }

    Ok(state)
}

pub(super) fn physical(
    reader: &mut (impl std::io::Read + std::io::Seek),
) -> std::io::Result<(u64, u64)> {
    use std::io::SeekFrom;

    let resume = reader.stream_position()?;

    let result = (|| {
        let length = reader.seek(SeekFrom::End(0))?;
        reader.seek(SeekFrom::Start(0))?;

        let mut remaining = length;
        let mut state = 0;

        while remaining > 0 {
            let count = remaining.min(1024 * 1024) as usize;
            state = read_update(reader, state, count)?;
            remaining -= count as u64;
        }

        Ok((length, state))
    })();

    reader.seek(SeekFrom::Start(resume))?;
    result
}

#[cfg(test)]
#[test]
fn physical_receipt_detects_same_length_changes() {
    use std::io::Cursor;

    let mut reader = Cursor::new(b"123456789".to_vec());
    reader.set_position(3);

    let original = physical(&mut reader).unwrap();

    assert_eq!(original, (9, 0x6C40DF5F0B497347));
    assert_eq!(reader.position(), 3);

    reader.get_mut()[0] ^= 1;

    let changed = physical(&mut reader).unwrap();

    assert_eq!(original.0, changed.0);
    assert_ne!(original.1, changed.1);
    assert_eq!(reader.position(), 3);
}
