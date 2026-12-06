use super::{LocationIndex, ReferenceIndex};
use std::io::{self, Write};

pub(super) fn write(
    output: &mut impl Write,
    physical: (u64, u64),
    locations: &LocationIndex,
    known: &ReferenceIndex,
) -> io::Result<()> {
    let mut checksum = 0;

    let mut emit = |bytes: &[u8]| -> io::Result<()> {
        output.write_all(bytes)?;
        checksum = super::super::integrity::update(checksum, bytes);
        Ok(())
    };

    let candidates: usize = known.values().map(Vec::len).sum();

    emit(b"OIX1")?;
    emit(&physical.0.to_le_bytes())?;
    emit(&physical.1.to_le_bytes())?;

    emit(&(locations.records.len() as u64).to_le_bytes())?;
    emit(&(locations.literals.len() as u64).to_le_bytes())?;
    emit(&(candidates as u64).to_le_bytes())?;

    for &offset in &locations.records {
        emit(&offset.to_le_bytes())?;
    }

    for (&offset, &len) in &locations.literals {
        let len = u32::try_from(len).map_err(io::Error::other)?;

        emit(&offset.to_le_bytes())?;
        emit(&len.to_le_bytes())?;
    }

    for (&(fingerprint, _), offsets) in known {
        for &offset in offsets {
            emit(&offset.to_le_bytes())?;
            emit(&fingerprint.to_le_bytes())?;
        }
    }

    output.write_all(&checksum.to_le_bytes())?;

    Ok(())
}

use std::io::{Read, Seek, SeekFrom};

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid persistent index",
    )
}

fn take<const N: usize>(
    input: &mut impl Read,
    checksum: &mut u64,
) -> io::Result<[u8; N]> {
    let mut bytes = [0u8; N];
    input.read_exact(&mut bytes)?;

    *checksum = super::super::integrity::update(
        *checksum, &bytes,
    );

    Ok(bytes)
}

fn header(
    input: &mut (impl Read + Seek),
    physical: (u64, u64),
    max_index_bytes: usize,
) -> io::Result<([u64; 3], u64)> {
    let length = input.seek(SeekFrom::End(0))?;

    if length < 52 || length > max_index_bytes as u64 {
        return Err(invalid());
    }

    input.seek(SeekFrom::Start(0))?;
    let mut checksum = 0;

    if &take::<4>(input, &mut checksum)? != b"OIX1" {
        return Err(invalid());
    }

    let size = u64::from_le_bytes(take(input, &mut checksum)?);
    let crc = u64::from_le_bytes(take(input, &mut checksum)?);

    if (size, crc) != physical {
        return Err(invalid());
    }

    let records = u64::from_le_bytes(take(input, &mut checksum)?);
    let literals = u64::from_le_bytes(take(input, &mut checksum)?);
    let candidates = u64::from_le_bytes(take(input, &mut checksum)?);

    let expected = encoded_size(
        records, literals, candidates,
    )?;

    if expected != length || candidates > literals {
        return Err(invalid());
    }

    Ok(([records, literals, candidates], checksum))
}

pub(super) fn read(
    input: &mut (impl Read + Seek),
    physical: (u64, u64),
    max_index_bytes: usize,
) -> io::Result<(LocationIndex, ReferenceIndex)> {
    let ([records, literals, candidates], mut checksum) =
        header(input, physical, max_index_bytes)?;

    let mut locations = LocationIndex::default();
    let mut known = ReferenceIndex::new();
    let mut seen = std::collections::HashSet::new();

    for _ in 0..records {
        let offset = u64::from_le_bytes(
            take(input, &mut checksum)?
        );

        if offset < 4 || offset >= physical.0
            || locations.records.last()
                .is_some_and(|&prior| offset <= prior)
        {
            return Err(invalid());
        }

        locations.records.push(offset);
    }

    if physical.0 < 4
        || locations.records.first().copied()
            != (physical.0 > 4).then_some(4)
    {
        return Err(invalid());
    }

    for _ in 0..literals {
        let offset = u64::from_le_bytes(
            take(input, &mut checksum)?
        );
        let len = u32::from_le_bytes(
            take(input, &mut checksum)?
        ) as usize;

        if offset < 25 || len == 0
            || !offset.checked_add(len as u64)
                .is_some_and(|end| end <= physical.0)
            || locations.literals.insert(offset, len).is_some()
        {
            return Err(invalid());
        }
    }

    for _ in 0..candidates {
        let offset = u64::from_le_bytes(
            take(input, &mut checksum)?
        );
        let fingerprint = u64::from_le_bytes(
            take(input, &mut checksum)?
        );

        let len = *locations.literals.get(&offset)
            .ok_or_else(invalid)?;

        if len <= 8 || !seen.insert(offset) {
            return Err(invalid());
        }

        known.entry((fingerprint, len))
            .or_default().push(offset);
    }

    if locations.literals.values()
        .filter(|&&len| len > 8).count() != seen.len()
    {
        return Err(invalid());
    }

    let mut stored = [0u8; 8];
    input.read_exact(&mut stored)?;

    if u64::from_le_bytes(stored) != checksum {
        return Err(invalid());
    }

    Ok((locations, known))
}

pub(super) fn publish(
    destination: &std::path::Path,
    write_index: impl FnOnce(
        &mut std::io::BufWriter<std::fs::File>
    ) -> io::Result<()>,
) -> io::Result<()> {
    use std::fs::{self, OpenOptions};
    use std::io::BufWriter;

    let temporary = destination.with_extension("pending");

    let output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;

    let result = (|| {
        output.try_lock()?;
        let mut output = BufWriter::new(output);

        write_index(&mut output)?;
        output.flush()?;
        output.get_ref().sync_all()?;

        drop(output);
        fs::hard_link(&temporary, destination)?;

        Ok(())
    })();

    let _ = fs::remove_file(&temporary);
    result
}

#[cfg(test)]
#[test]
fn publication_preserves_existing_information() {
    let root = std::env::temp_dir().join(format!(
        "outflo-publication-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_nanos()
    ));

    std::fs::create_dir(&root).unwrap();

    let destination = root.join("index.bin");
    let pending = destination.with_extension("pending");

    let result = publish(&destination, |output| {
        output.write_all(b"incomplete")?;
        Err(io::Error::other("Simulated interruption"))
    });

    assert!(result.is_err());
    assert!(!destination.exists());
    assert!(!pending.exists());

    std::fs::write(&pending, b"interrupted").unwrap();

    assert!(publish(&destination, |output| {
        output.write_all(b"replacement")
    }).is_err());

    assert_eq!(std::fs::read(&pending).unwrap(), b"interrupted");
    assert!(!destination.exists());

    std::fs::remove_file(&pending).unwrap();

    publish(&destination, |output| {
        output.write_all(b"complete")
    }).unwrap();

    assert!(!pending.exists());

    assert!(publish(&destination, |output| {
        output.write_all(b"replacement")
    }).is_err());

    assert_eq!(std::fs::read(&destination).unwrap(), b"complete");
    assert!(!pending.exists());

    std::fs::remove_dir_all(root).unwrap();
}

pub(super) fn encoded_size(
    records: u64,
    literals: u64,
    candidates: u64,
) -> io::Result<u64> {
    records.checked_mul(8)
        .and_then(|n| n.checked_add(literals.checked_mul(12)?))
        .and_then(|n| n.checked_add(candidates.checked_mul(16)?))
        .and_then(|n| n.checked_add(52))
        .ok_or_else(invalid)
}

#[cfg(test)]
#[test]
fn index_size_preserves_exact_boundaries() {
    assert_eq!(encoded_size(0, 0, 0).unwrap(), 52);
    assert_eq!(encoded_size(1, 1, 1).unwrap(), 88);
    assert_eq!(encoded_size(2, 2, 2).unwrap(), 124);

    assert_eq!(
        encoded_size(1_000_000, 1_000_000, 1_000_000).unwrap(),
        36_000_052
    );

    assert!(encoded_size(u64::MAX, 0, 0).is_err());
    assert!(encoded_size(0, u64::MAX, 0).is_err());
    assert!(encoded_size(0, 0, u64::MAX).is_err());
    assert!(encoded_size(u64::MAX / 8, 0, 0).is_err());
}
