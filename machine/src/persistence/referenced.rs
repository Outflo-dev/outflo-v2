use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

fn number(file: &mut File, n: usize) -> io::Result<()> {
    let n = u32::try_from(n).map_err(io::Error::other)?;
    file.write_all(&n.to_le_bytes())
}

fn literal(file: &mut File, bytes: &[u8]) -> io::Result<()> {
    if !bytes.is_empty() {
        file.write_all(&[0])?;
        number(file, bytes.len())?;
        file.write_all(bytes)?;
    }
    Ok(())
}

fn offset(whole: &[u8], part: &[u8]) -> io::Result<usize> {
    let start = (part.as_ptr() as usize)
        .checked_sub(whole.as_ptr() as usize)
        .ok_or_else(|| io::Error::other("Invalid offset"))?;
    let end = start.checked_add(part.len())
        .ok_or_else(|| io::Error::other("Invalid length"))?;
    if whole.get(start..end) != Some(part) {
        return Err(io::Error::other("Invalid reference"));
    }
    Ok(start)
}

pub fn write_pair(
    path: &Path,
    prior: &[u8],
    current: &[u8],
    prior_parts: &[&[u8]],
    current_parts: &[&[u8]],
) -> io::Result<(usize, usize)> {
    let mut known = HashMap::new();

    for &part in prior_parts {
        known.insert(part, offset(prior, part)?);
    }

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;

    file.write_all(b"OFR1")?;
    number(&mut file, prior.len())?;
    number(&mut file, current.len())?;
    file.write_all(prior)?;

    let mut cursor = 0;
    let mut count = 0;
    let mut repeated = 0;

    for &part in current_parts {
        if part.is_empty() {
            continue;
        }

        if let Some(&reference) = known.get(part) {
            let start = offset(current, part)?;

            if start < cursor {
                return Err(io::Error::other("Overlapping reference"));
            }

            literal(&mut file, &current[cursor..start])?;

            file.write_all(&[1])?;
            number(&mut file, reference)?;
            number(&mut file, part.len())?;

            cursor = start + part.len();
            count += 1;
            repeated += part.len();
        }
    }

    literal(&mut file, &current[cursor..])?;
    file.sync_all()?;

    Ok((count, repeated))
}

fn read_number(file: &mut File) -> io::Result<usize> {
    use std::io::Read;
    let mut bytes = [0u8; 4];
    file.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes) as usize)
}

pub fn read_pair(path: &Path, max_bytes: usize) -> io::Result<Vec<u8>> {
    use std::io::Read;

    let invalid = || io::Error::other("Invalid representation");
    let mut file = File::open(path)?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;

    if &magic != b"OFR1" {
        return Err(invalid());
    }

    let prior = read_number(&mut file)?;
    let current = read_number(&mut file)?;
    let total = prior.checked_add(current).ok_or_else(invalid)?;

    if total > max_bytes {
        return Err(invalid());
    }

    let mut output = Vec::new();
    output.try_reserve_exact(total).map_err(io::Error::other)?;
    output.resize(prior, 0);
    file.read_exact(&mut output)?;

    while output.len() < total {
        let mut tag = [0u8; 1];
        file.read_exact(&mut tag)?;

        let start = match tag[0] {
            0 => None,
            1 => Some(read_number(&mut file)?),
            _ => return Err(invalid()),
        };

        let len = read_number(&mut file)?;

        if len == 0 || len > total - output.len() {
            return Err(invalid());
        }

        if let Some(start) = start {
            let end = start.checked_add(len).ok_or_else(invalid)?;
            if end > prior {
                return Err(invalid());
            }
            output.extend_from_within(start..end);
        } else {
            let position = output.len();
            output.resize(position + len, 0);
            file.read_exact(&mut output[position..])?;
        }
    }

    if file.read(&mut [0u8; 1])? != 0 {
        return Err(invalid());
    }

    Ok(output)
}

#[derive(Default)]
struct LocationIndex {
    records: Vec<u64>,
    literals: HashMap<u64, usize>,
}

pub struct ReferenceLog {
    checksummed: bool,
    locations: LocationIndex,
    file: File,
    known: ReferenceIndex,
    next_identity: u64,
    healthy: bool,
}

impl ReferenceLog {
    pub fn create(path: &Path) -> io::Result<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)?;

        file.try_lock()?;
        file.write_all(b"OFL2")?;

        Ok(Self {
            file,
            checksummed: true,
            known: HashMap::new(),
            locations: LocationIndex::default(),
            next_identity: 1,
            healthy: true,
        })
    }

    pub(crate) fn logical_len(&self) -> io::Result<u64> {
        Ok(self.file.metadata()?.len())
    }

    pub fn next_identity(&self) -> io::Result<u64> {
        if !self.healthy {
            return Err(io::Error::other("Unhealthy persistence"));
        }
        Ok(self.next_identity)
    }

}

impl ReferenceLog {
    pub fn persist(
        &mut self,
        emission: &crate::emission::Emission<'_>,
        parts: &[&[u8]],
    ) -> io::Result<(usize, usize)> {
        if !self.checksummed {
            return Err(io::Error::other(
                "Legacy log does not support new Admission"
            ));
        }

        let identity = self.next_identity()?;

        if emission.identity() != identity {
            return Err(io::Error::other("Unexpected identity"));
        }

        let next = identity.checked_add(1)
            .ok_or_else(|| io::Error::other("Identity exhausted"))?;

        let information = emission.information();
        let provenance = emission.provenance();

        u32::try_from(information.len()).map_err(io::Error::other)?;
        u32::try_from(provenance.len()).map_err(io::Error::other)?;

        let mut cursor = 0;

        for &part in parts {
            let start = offset(information, part)?;
            if part.is_empty() || start < cursor {
                return Err(io::Error::other("Invalid partition"));
            }
            cursor = start + part.len();
        }

        use std::io::Seek;
        let record_start = self.file.stream_position()?;
        self.healthy = false;

        self.file.write_all(&identity.to_le_bytes())?;
        number(&mut self.file, provenance.len())?;
        number(&mut self.file, information.len())?;
        self.file.write_all(provenance)?;

        cursor = 0;
        let mut count = 0;
        let mut repeated = 0;

        for &part in parts {
            let start = offset(information, part)?;

            self.write_literal(&information[cursor..start])?;

            if self.write_part(part)? {
                count += 1;
                repeated += part.len();
            }

            cursor = start + part.len();
        }

        self.write_literal(&information[cursor..])?;

        let checksum = super::integrity::emission(
            identity, provenance, information,
        );

        self.file.write_all(&checksum.to_le_bytes())?;
        self.file.sync_all()?;
        self.locations.records.push(record_start);
        self.next_identity = next;
        self.healthy = true;

        Ok((count, repeated))
    }
}

fn scan_log(
    file: &mut File,
    max_bytes: usize,
    known: Option<&mut ReferenceIndex>,
    target: Option<u64>,
    indexed: Option<&LocationIndex>,
) -> io::Result<(Vec<(u64, Vec<u8>, Vec<u8>)>, u64, LocationIndex)> {
    let mut verified_end = 0;

    scan_log_with_boundary(
        file, max_bytes, known, target,
        indexed, &mut verified_end,
    )
}

fn scan_log_with_boundary(
    file: &mut File,
    max_bytes: usize,
    mut known: Option<&mut ReferenceIndex>,
    target: Option<u64>,
    indexed: Option<&LocationIndex>,
    verified_end: &mut u64,
) -> io::Result<(Vec<(u64, Vec<u8>, Vec<u8>)>, u64, LocationIndex)> {
    use std::io::{Read, Seek, SeekFrom};

    let invalid = || io::Error::other("Invalid reference log");
    file.seek(SeekFrom::Start(0))?;
    let length = file.metadata()?.len();

    let skip = |file: &mut File, len: usize| -> io::Result<()> {
        let end = file.stream_position()?
            .checked_add(len as u64)
            .filter(|&n| n <= length)
            .ok_or_else(invalid)?;
        file.seek(SeekFrom::Start(end))?;
        Ok(())
    };

    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;

    let checksummed = match &magic {
        b"OFL1" => false,
        b"OFL2" => true,
        _ => return Err(invalid()),
    };

    *verified_end = file.stream_position()?;

    let mut records = Vec::new();
    let mut locations = LocationIndex::default();
    let mut remaining = max_bytes;
    let mut scratch = Vec::new();
    let mut next_identity = 1u64;

    if let Some(index) = indexed {
        let identity = target.ok_or_else(invalid)?;
        let slot = identity.checked_sub(1)
            .and_then(|n| usize::try_from(n).ok());

        let Some(&start) = slot.and_then(|n| index.records.get(n)) else {
            return Ok((records, next_identity, locations));
        };

        file.seek(SeekFrom::Start(start))?;
        next_identity = identity;
    }

    while file.stream_position()? < length {
        locations.records.push(file.stream_position()?);
        let mut id = [0u8; 8];
        file.read_exact(&mut id)?;
        let identity = u64::from_le_bytes(id);

        if identity != next_identity {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid Emission identity sequence",
            ));
        }

        next_identity = next_identity.checked_add(1)
            .ok_or_else(invalid)?;

        let selected = known.is_none()
            && (target.is_none() || target == Some(identity));

        let plen = read_number(file)?;
        let ilen = read_number(file)?;

        let mut stream_checksum =
            if checksummed && known.is_some() {
                Some(super::integrity::header(identity, plen, ilen))
            } else {
                None
            };

        let mut provenance = Vec::new();
        let mut information = Vec::new();

        if selected {
            remaining = remaining.checked_sub(plen)
                .and_then(|n| n.checked_sub(ilen))
                .ok_or_else(invalid)?;

            provenance.resize(plen, 0);
            file.read_exact(&mut provenance)?;
            information.try_reserve_exact(ilen)
                .map_err(io::Error::other)?;
        } else if let Some(state) = stream_checksum.as_mut() {
            *state = super::integrity::read_update(file, *state, plen)?;
        } else {
            skip(file, plen)?;
        }

        let mut position = 0;

        while position < ilen {
            let mut tag = [0u8; 1];
            file.read_exact(&mut tag)?;

            let reference = match tag[0] {
                0 => None,
                1 => {
                    let mut bytes = [0u8; 8];
                    file.read_exact(&mut bytes)?;
                    Some(u64::from_le_bytes(bytes))
                }
                _ => return Err(invalid()),
            };

            let len = read_number(file)?;

            if len == 0 || len > ilen - position {
                return Err(invalid());
            }

            if selected {
                information.resize(position + len, 0);
            }

            if let Some(offset) = reference {
                if indexed.unwrap_or(&locations).literals.get(&offset) != Some(&len) {
                    return Err(invalid());
                }

                if selected {
                    let resume = file.stream_position()?;

                    if !offset.checked_add(len as u64)
                        .is_some_and(|end| end <= resume.saturating_sub(13))
                    {
                        return Err(invalid());
                    }
                    file.seek(SeekFrom::Start(offset))?;
                    file.read_exact(&mut information[position..])?;
                    file.seek(SeekFrom::Start(resume))?;
                } else if let Some(state) = stream_checksum.as_mut() {
                    let resume = file.stream_position()?;
                    file.seek(SeekFrom::Start(offset))?;
                    *state = super::integrity::read_update(file, *state, len)?;
                    file.seek(SeekFrom::Start(resume))?;
                }
            } else {
                let offset = file.stream_position()?;
                locations.literals.insert(offset, len);

                if selected {
                    file.read_exact(&mut information[position..])?;

                } else if len <= 8 {
                    if let Some(state) = stream_checksum.as_mut() {
                        *state = super::integrity::read_update(file, *state, len)?;
                    } else {
                        skip(file, len)?;
                    }
                } else if let Some(index) = known.as_deref_mut() {
                    if len > max_bytes {
                        return Err(invalid());
                    }
                    scratch.try_reserve_exact(
                        len.saturating_sub(scratch.len())
                    ).map_err(io::Error::other)?;
                    scratch.resize(len, 0);
                    file.read_exact(&mut scratch)?;
                    if let Some(state) = stream_checksum.as_mut() {
                        *state = super::integrity::update(*state, &scratch);
                    }
                    index.entry(fingerprint(&scratch))
                        .or_default().push(offset);
                } else {
                    skip(file, len)?;
                }
            }

            position += len;
        }

        let mut checksum_bytes = [0u8; 8];

        if checksummed {
            let checksum = &mut checksum_bytes;
            file.read_exact(checksum)?;

            if selected {
                let expected = u64::from_le_bytes(*checksum);
                let actual = super::integrity::emission(
                    identity, &provenance, &information,
                );

                if actual != expected {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Emission integrity mismatch",
                    ));
                }
            }
        }

        if let Some(actual) = stream_checksum {
            if actual != u64::from_le_bytes(checksum_bytes) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Emission integrity mismatch during reopening",
                ));
            }
        }

        *verified_end = file.stream_position()?;

        if selected {
            records.push((identity, provenance, information));

            if target.is_some() {
                break;
            }
        }
    }

    Ok((records, next_identity, locations))
}

pub fn read_log(
    path: &Path,
    max_bytes: usize,
) -> io::Result<Vec<(u64, Vec<u8>, Vec<u8>)>> {
    Ok(scan_log(&mut open_reader(path)?, max_bytes, None, None, None)?.0)
}

pub fn read_emission(
    path: &Path,
    identity: u64,
    max_bytes: usize,
) -> io::Result<Option<(Vec<u8>, Vec<u8>)>> {
    let (records, _, _) = scan_log(
        &mut open_reader(path)?,
        max_bytes,
        None,
        Some(identity),
        None,
    )?;

    Ok(records.into_iter().next()
        .map(|(_, provenance, information)| (provenance, information)))
}

impl ReferenceLog {
    pub fn open(path: &Path, max_bytes: usize) -> io::Result<Self> {
        Self::open_internal(path, max_bytes, None)
            .map(|(log, _)| log)
    }

    pub fn open_with_index(
        path: &Path,
        checkpoint: &Path,
        max_bytes: usize,
        max_index_bytes: usize,
    ) -> io::Result<(Self, bool)> {
        Self::open_internal(
            path, max_bytes,
            Some((checkpoint, max_index_bytes)),
        )
    }

    fn open_internal(
        path: &Path,
        max_bytes: usize,
        checkpoint: Option<(&Path, usize)>,
    ) -> io::Result<(Self, bool)> {
        use std::io::{Read, Seek, SeekFrom, BufReader};

        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;

        file.try_lock()?;

        let mut magic = [0u8; 4];
        file.read_exact(&mut magic)?;

        let checksummed = match &magic {
            b"OFL1" => false,
            b"OFL2" => true,
            _ => return Err(io::Error::other("Invalid format")),
        };

        if checksummed {
            if let Some((path, allowance)) = checkpoint {
                if let Ok(input) = open_reader(path) {
                    let physical =
                        super::integrity::physical(&mut file)?;

                    if let Ok((locations, known)) = index::read(
                        &mut BufReader::new(input),
                        physical, allowance,
                    ) {
                        if locations.literals.values()
                            .all(|&len| len <= 8 || len <= max_bytes)
                        {
                            let next_identity =
                                locations.records.len() as u64 + 1;

                            file.seek(SeekFrom::End(0))?;

                            return Ok((Self {
                                file,
                                checksummed,
                                known,
                                locations,
                                next_identity,
                                healthy: true,
                            }, true));
                        }
                    }
                }
            }
        }

        let mut known = ReferenceIndex::new();

        let (_, next_identity, locations) = scan_log(
            &mut file, max_bytes,
            Some(&mut known), None, None,
        )?;

        Ok((Self {
            file,
            checksummed,
            known,
            locations,
            next_identity,
            healthy: true,
        }, false))
    }
}

impl ReferenceLog {
    pub fn index_statistics(&self) -> (usize, usize, usize) {
        (
            self.known.values().map(Vec::len).sum(),
            self.known.capacity(),
            self.known.len() * std::mem::size_of::<(u64, usize)>() + self.known.values().map(Vec::len).sum::<usize>() * 8,
        )
    }
}

type ReferenceIndex = HashMap<(u64, usize), Vec<u64>>;

fn fingerprint(bytes: &[u8]) -> (u64, usize) {
    (super::integrity::update(0, bytes), bytes.len())
}

impl ReferenceLog {
    fn write_literal(&mut self, part: &[u8]) -> io::Result<()> {
        use std::io::Seek;

        if part.is_empty() {
            return Ok(());
        }

        let position = self.file.stream_position()? + 5;

        literal(&mut self.file, part)?;
        self.locations.literals.insert(position, part.len());

        if part.len() > 8 {
            self.known.entry(fingerprint(part))
                .or_default().push(position);
        }

        Ok(())
    }

    fn write_part(&mut self, part: &[u8]) -> io::Result<bool> {
        use std::io::{Read, Seek, SeekFrom};

        if part.len() <= 8 {
            self.write_literal(part)?;
            return Ok(false);
        }

        let key = fingerprint(part);
        let resume = self.file.stream_position()?;
        let mut matched = None;

        if let Some(offsets) = self.known.get(&key) {
            let mut candidate = vec![0u8; part.len()];

            for &position in offsets {
                self.file.seek(SeekFrom::Start(position))?;
                self.file.read_exact(&mut candidate)?;

                if candidate.as_slice() == part {
                    matched = Some(position);
                    break;
                }
            }

            self.file.seek(SeekFrom::Start(resume))?;
        }

        if let Some(position) = matched {
            self.file.write_all(&[1])?;
            self.file.write_all(&position.to_le_bytes())?;
            number(&mut self.file, part.len())?;
            Ok(true)
        } else {
            self.write_literal(part)?;
            Ok(false)
        }
    }
}

#[cfg(test)]
mod reference_log_tests {
    use super::*;
    use crate::emission::Emission;

    #[test]
    fn reopening_does_not_reconstruct_history() {
        let path = std::env::temp_dir().join(format!(
            "outflo-reopen-{}-{}.bin",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        let bytes = [0x5a; 128];
        let parts = [&bytes[..]];

        let mut log = ReferenceLog::create(&path).unwrap();

        for id in 1..=4 {
            let emission = Emission::new(id, b"test", &bytes);
            log.persist(&emission, &parts).unwrap();
        }

        drop(log);

        assert!(read_log(&path, 128).is_err());

        let mut log = ReferenceLog::open(&path, 128).unwrap();
        assert_eq!(log.next_identity().unwrap(), 5);

        let emission = Emission::new(5, b"test", &bytes);
        assert_eq!(
            log.persist(&emission, &parts).unwrap(),
            (1, 128)
        );

        drop(log);

        let recovered = read_log(&path, 1024).unwrap();

        assert_eq!(recovered.len(), 5);

        for (i, (id, provenance, information)) in
            recovered.iter().enumerate()
        {
            assert_eq!(*id, i as u64 + 1);
            assert_eq!(provenance.as_slice(), b"test");
            assert_eq!(information.as_slice(), &bytes);
        }

        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
#[test]
fn references_must_reduce_storage() {
    use crate::emission::Emission;

    let path = std::env::temp_dir().join(format!(
        "outflo-reference-boundary-{}.bin",
        std::process::id()
    ));

    let bytes = b"1234567abcdefghABCDEFGHI";
    let parts = [&bytes[..7], &bytes[7..15], &bytes[15..]];

    let mut log = ReferenceLog::create(&path).unwrap();

    assert_eq!(
        log.persist(&Emission::new(1, b"", bytes), &parts).unwrap(),
        (0, 0)
    );

    assert_eq!(log.index_statistics().0, 1);

    drop(log);

    let mut log = ReferenceLog::open(&path, 1024).unwrap();

    assert_eq!(log.index_statistics().0, 1);

    assert_eq!(
        log.persist(&Emission::new(2, b"", bytes), &parts).unwrap(),
        (1, 9)
    );

    drop(log);

    let recovered = read_log(&path, 1024).unwrap();

    assert_eq!(recovered.len(), 2);

    for (_, _, information) in recovered {
        assert_eq!(information.as_slice(), bytes);
    }

    std::fs::remove_file(path).unwrap();
}

impl ReferenceLog {
    pub fn read_indexed(
        &mut self,
        identity: u64,
        max_bytes: usize,
    ) -> io::Result<Option<(Vec<u8>, Vec<u8>)>> {
        self.read_owned(identity, max_bytes, true)
    }

    pub fn read_sequential(
        &mut self,
        identity: u64,
        max_bytes: usize,
    ) -> io::Result<Option<(Vec<u8>, Vec<u8>)>> {
        self.read_owned(identity, max_bytes, false)
    }

    fn read_owned(
        &mut self,
        identity: u64,
        max_bytes: usize,
        indexed: bool,
    ) -> io::Result<Option<(Vec<u8>, Vec<u8>)>> {
        use std::io::{Seek, SeekFrom};

        self.next_identity()?;

        let resume = self.file.stream_position()?;

        let result = scan_log(
            &mut self.file,
            max_bytes,
            None,
            Some(identity),
            indexed.then_some(&self.locations),
        );

        if let Err(error) = self.file.seek(SeekFrom::Start(resume)) {
            self.healthy = false;
            return Err(error);
        }

        let (records, _, _) = result?;

        Ok(records.into_iter().next()
            .map(|(_, provenance, information)| {
                (provenance, information)
            }))
    }
}

#[cfg(test)]
#[test]
fn indexed_retrieval_preserves_continuity() {
    use crate::emission::Emission;

    let path = std::env::temp_dir().join(format!(
        "outflo-indexed-{}.bin",
        std::process::id()
    ));

    let a = b"ABCDEFGHIABCDEFGHI";
    let b = b"ABCDEFGHI123456789";
    let c = b"123456789";

    let mut log = ReferenceLog::create(&path).unwrap();

    log.persist(
        &Emission::new(1, b"first", a),
        &[&a[..9], &a[9..]],
    ).unwrap();

    log.persist(
        &Emission::new(2, b"second", b),
        &[&b[..9], &b[9..]],
    ).unwrap();

    assert_eq!(
        log.read_indexed(2, 1024).unwrap(),
        Some((b"second".to_vec(), b.to_vec()))
    );

    drop(log);

    let original = std::fs::read(&path).unwrap();
    let mut log = ReferenceLog::open(&path, 1024).unwrap();

    assert_eq!(
        log.read_indexed(1, 1024).unwrap(),
        Some((b"first".to_vec(), a.to_vec()))
    );

    assert_eq!(
        log.read_indexed(2, 1024).unwrap(),
        Some((b"second".to_vec(), b.to_vec()))
    );

    assert_eq!(log.read_indexed(0, 1024).unwrap(), None);
    assert_eq!(log.read_indexed(3, 1024).unwrap(), None);
    assert!(log.read_indexed(2, 1).is_err());

    {
        use std::io::{Read, Seek, SeekFrom};

        let resume = log.file.stream_position().unwrap();
        log.file.seek(SeekFrom::Start(0)).unwrap();

        let mut current = Vec::new();
        log.file.read_to_end(&mut current).unwrap();

        assert_eq!(current, original);
        log.file.seek(SeekFrom::Start(resume)).unwrap();
    }

    assert_eq!(
        log.persist(&Emission::new(3, b"third", c), &[c]).unwrap(),
        (1, 9)
    );

    assert_eq!(
        log.read_indexed(3, 1024).unwrap(),
        Some((b"third".to_vec(), c.to_vec()))
    );

    drop(log);

    assert_eq!(
        read_log(&path, 1024).unwrap(),
        vec![
            (1, b"first".to_vec(), a.to_vec()),
            (2, b"second".to_vec(), b.to_vec()),
            (3, b"third".to_vec(), c.to_vec()),
        ]
    );

    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn detects_persisted_corruption() {
    use crate::emission::Emission;

    let path = std::env::temp_dir().join(format!(
        "outflo-corruption-{}.bin",
        std::process::id()
    ));

    let bytes = b"ABCDEFGHI";
    let mut log = ReferenceLog::create(&path).unwrap();

    log.persist(
        &Emission::new(1, b"meta", bytes), &[bytes]
    ).unwrap();

    assert_eq!(
        log.persist(
            &Emission::new(2, b"next", bytes), &[bytes]
        ).unwrap(),
        (1, 9)
    );

    drop(log);

    let original = std::fs::read(&path).unwrap();
    assert_eq!(&original[..4], b"OFL2");

    for (position, affected) in [
        (20, 1),
        (29, 1),
        (38, 1),
        (original.len() - 1, 2),
        (29, 2),
    ] {
        let mut changed = original.clone();
        changed[position] ^= 1;

        std::fs::write(&path, &original).unwrap();
        let mut log = ReferenceLog::open(&path, 1024).unwrap();

        {
            use std::io::{Seek, SeekFrom};

            log.file.seek(SeekFrom::Start(position as u64)).unwrap();
            log.file.write_all(&changed[position..position + 1]).unwrap();
            log.file.sync_all().unwrap();
        }

        assert!(log.read_indexed(affected, 1024).is_err());

        drop(log);

        assert!(read_log(&path, 1024).is_err());
        assert!(read_emission(&path, affected, 1024).is_err());

        assert!(ReferenceLog::open(&path, 1024).is_err());
    }

    std::fs::write(&path, &original).unwrap();
    assert_eq!(read_log(&path, 1024).unwrap().len(), 2);

    std::fs::remove_file(path).unwrap();
}

#[derive(Debug, PartialEq, Eq)]
pub struct RecoveryReport {
    pub original_bytes: u64,
    pub recovered_bytes: u64,
    pub unrecovered_bytes: u64,
    pub recovered_emissions: u64,
}

pub fn recover_incomplete_tail(
    source: &Path,
    destination: &Path,
    max_bytes: usize,
) -> io::Result<RecoveryReport> {
    use std::io::{Read, Seek, SeekFrom};

    let mut input = open_reader(source)?;
    let original_bytes = input.metadata()?.len();

    let mut magic = [0u8; 4];
    input.read_exact(&mut magic)?;

    if &magic != b"OFL2" {
        return Err(io::Error::other(
            "Recovery requires integrity-protected information"
        ));
    }

    let mut known = HashMap::new();
    let mut verified_end = 0;

    match scan_log_with_boundary(
        &mut input,
        max_bytes,
        Some(&mut known),
        None,
        None,
        &mut verified_end,
    ) {
        Ok(_) => return Err(io::Error::other(
            "No incomplete tail detected"
        )),
        Err(error) if error.kind() ==
            io::ErrorKind::UnexpectedEof => {}
        Err(error) => return Err(error),
    }

    if verified_end < 4 || verified_end >= original_bytes
        || input.metadata()?.len() != original_bytes
    {
        return Err(io::Error::other(
            "Invalid recovery boundary"
        ));
    }

    drop(known);

    input.seek(SeekFrom::Start(0))?;

    let mut output = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(destination)?;

    output.try_lock()?;

    let copied = io::copy(
        &mut Read::take(&mut input, verified_end),
        &mut output,
    )?;

    if copied != verified_end
        || input.metadata()?.len() != original_bytes
    {
        return Err(io::Error::other(
            "Recovery copy incomplete or source changed"
        ));
    }

    output.sync_all()?;
    let mut known = HashMap::new();

    let (_, next_identity, _) = scan_log(
        &mut output, max_bytes,
        Some(&mut known), None, None,
    )?;

    let recovered_emissions = next_identity - 1;

    Ok(RecoveryReport {
        original_bytes,
        recovered_bytes: copied,
        unrecovered_bytes: original_bytes - copied,
        recovered_emissions,
    })
}

#[cfg(test)]
#[test]
fn recovers_every_incomplete_tail_boundary() {
    use crate::emission::Emission;

    let root = std::env::temp_dir().join(format!(
        "outflo-recovery-{}", std::process::id()
    ));

    std::fs::create_dir(&root).unwrap();

    let source = root.join("source.bin");
    let damaged = root.join("damaged.bin");
    let destination = root.join("recovered.bin");

    let a = b"ABCDEFGHI";
    let b = b"ABCDEFGHI123456789";

    let mut log = ReferenceLog::create(&source).unwrap();
    log.persist(&Emission::new(1, b"first", a), &[a]).unwrap();

    let prefix = {
        use std::io::{Read, Seek, SeekFrom};

        let resume = log.file.stream_position().unwrap();
        log.file.seek(SeekFrom::Start(0)).unwrap();

        let mut bytes = Vec::new();
        log.file.read_to_end(&mut bytes).unwrap();

        log.file.seek(SeekFrom::Start(resume)).unwrap();
        bytes
    };

    log.persist(
        &Emission::new(2, b"second", b),
        &[&b[..9], &b[9..]],
    ).unwrap();

    drop(log);

    let complete = std::fs::read(&source).unwrap();

    for end in prefix.len() + 1..complete.len() {
        std::fs::write(&damaged, &complete[..end]).unwrap();

        let report = recover_incomplete_tail(
            &damaged, &destination, 1024,
        ).unwrap();

        assert_eq!(report.recovered_emissions, 1);
        assert_eq!(report.recovered_bytes, prefix.len() as u64);
        assert_eq!(report.unrecovered_bytes, (end - prefix.len()) as u64);

        assert_eq!(std::fs::read(&destination).unwrap(), prefix);
        assert_eq!(std::fs::read(&damaged).unwrap(), complete[..end]);

        let mut recovered = ReferenceLog::open(&destination, 1024).unwrap();
        assert_eq!(recovered.next_identity().unwrap(), 2);

        recovered.persist(
            &Emission::new(2, b"second", b),
            &[&b[..9], &b[9..]],
        ).unwrap();

        drop(recovered);

        assert_eq!(std::fs::read(&destination).unwrap(), complete);
        std::fs::remove_file(&destination).unwrap();
    }

    assert_eq!(std::fs::read(&source).unwrap(), complete);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(test)]
#[test]
fn prevents_multiple_write_owners() {
    use crate::emission::Emission;

    let path = std::env::temp_dir().join(format!(
        "outflo-exclusive-{}.bin",
        std::process::id()
    ));

    let mut owner = ReferenceLog::create(&path).unwrap();

    assert!(ReferenceLog::open(&path, 1024).is_err());

    let bytes = b"ABCDEFGHI";

    owner.persist(
        &Emission::new(1, b"first", bytes),
        &[bytes],
    ).unwrap();

    assert!(ReferenceLog::open(&path, 1024).is_err());

    drop(owner);

    let mut owner = ReferenceLog::open(&path, 1024).unwrap();

    assert_eq!(owner.next_identity().unwrap(), 2);

    assert_eq!(
        owner.read_indexed(1, 1024).unwrap(),
        Some((b"first".to_vec(), bytes.to_vec()))
    );

    assert!(ReferenceLog::open(&path, 1024).is_err());

    drop(owner);
    std::fs::remove_file(path).unwrap();
}


fn open_reader(path: &Path) -> io::Result<File> {
    let file = File::open(path)?;
    file.try_lock_shared()?;
    Ok(file)
}

#[cfg(test)]
#[test]
fn shared_readers_exclude_writer() {
    use crate::emission::Emission;

    let path = std::env::temp_dir().join(format!(
        "outflo-shared-{}.bin",
        std::process::id()
    ));

    let bytes = b"ABCDEFGHI";
    let mut log = ReferenceLog::create(&path).unwrap();

    log.persist(
        &Emission::new(1, b"first", bytes),
        &[bytes],
    ).unwrap();

    assert!(open_reader(&path).is_err());
    drop(log);

    let first = open_reader(&path).unwrap();
    let second = open_reader(&path).unwrap();

    assert!(ReferenceLog::open(&path, 1024).is_err());

    assert_eq!(
        read_emission(&path, 1, 1024).unwrap(),
        Some((b"first".to_vec(), bytes.to_vec()))
    );

    drop(first);
    assert!(ReferenceLog::open(&path, 1024).is_err());

    drop(second);

    let log = ReferenceLog::open(&path, 1024).unwrap();
    assert_eq!(log.next_identity().unwrap(), 2);

    drop(log);
    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn process_exit_releases_ownership() {
    use crate::emission::Emission;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    const KEY: &str = "OUTFLO_TEST_LOCK_PATH";

    if let Some(path) = std::env::var_os(KEY) {
        let path = std::path::PathBuf::from(path);
        let _owner = ReferenceLog::open(&path, 1024).unwrap();

        std::fs::write(path.with_extension("ready"), b"ready").unwrap();

        std::thread::sleep(Duration::from_secs(30));
        return;
    }

    let root = std::env::temp_dir().join(format!(
        "outflo-process-lock-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_nanos()
    ));

    std::fs::create_dir(&root).unwrap();

    let path = root.join("emissions.bin");
    let bytes = b"ABCDEFGHI";

    let mut log = ReferenceLog::create(&path).unwrap();
    log.persist(
        &Emission::new(1, b"first", bytes),
        &[bytes],
    ).unwrap();

    drop(log);

    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "persistence::referenced::process_exit_releases_ownership",
        ])
        .env(KEY, &path)
        .stdout(Stdio::null())
        .spawn().unwrap();

    let start = Instant::now();

    while !path.with_extension("ready").exists()
        && start.elapsed() < Duration::from_secs(10)
    {
        std::thread::sleep(Duration::from_millis(10));
    }

    let ready = path.with_extension("ready").exists();
    let writer_refused = ReferenceLog::open(&path, 1024).is_err();
    let reader_refused = open_reader(&path).is_err();

    child.kill().unwrap();
    child.wait().unwrap();

    assert!(ready);
    assert!(writer_refused);
    assert!(reader_refused);

    let mut log = ReferenceLog::open(&path, 1024).unwrap();

    assert_eq!(log.next_identity().unwrap(), 2);
    assert_eq!(
        log.read_indexed(1, 1024).unwrap(),
        Some((b"first".to_vec(), bytes.to_vec()))
    );

    drop(log);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(test)]
#[test]
fn redundancy_fingerprint_preserves_definition() {
    assert_eq!(fingerprint(b""), (0, 0));

    assert_eq!(
        fingerprint(b"123456789"),
        (0x6C40DF5F0B497347, 9)
    );
}

mod index;

#[cfg(test)]
#[test]
fn persistent_index_preserves_exact_relationships() {
    use crate::emission::Emission;
    use std::io::Cursor;

    let path = std::env::temp_dir().join(format!(
        "outflo-index-roundtrip-{}-{}.bin",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_nanos()
    ));

    let a = b"ABCDEFGHI";
    let b = b"ABCDEFGHI123456789";

    let mut log = ReferenceLog::create(&path).unwrap();

    log.persist(
        &Emission::new(1, b"first", a), &[a]
    ).unwrap();

    log.persist(
        &Emission::new(2, b"second", b),
        &[&b[..9], &b[9..]],
    ).unwrap();

    let physical = super::integrity::physical(
        &mut log.file
    ).unwrap();

    let mut encoded = Vec::new();

    index::write(
        &mut encoded, physical,
        &log.locations, &log.known,
    ).unwrap();

    assert_eq!(encoded.len(), 124);

    let (locations, known) = index::read(
        &mut Cursor::new(&encoded), physical, 1024,
    ).unwrap();

    assert_eq!(locations.records, log.locations.records);
    assert_eq!(locations.literals, log.locations.literals);
    assert_eq!(known, log.known);

    assert!(index::read(
        &mut Cursor::new(&encoded),
        (physical.0, physical.1 ^ 1), 1024,
    ).is_err());

    assert!(index::read(
        &mut Cursor::new(&encoded), physical, 123,
    ).is_err());

    let mut corrupted = encoded.clone();
    *corrupted.last_mut().unwrap() ^= 1;

    assert!(index::read(
        &mut Cursor::new(&corrupted), physical, 1024,
    ).is_err());

    drop(log);

    let reopened = ReferenceLog::open(&path, 1024).unwrap();

    assert_eq!(locations.records, reopened.locations.records);
    assert_eq!(locations.literals, reopened.locations.literals);
    assert_eq!(known, reopened.known);

    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn checkpoint_preserves_canonical_information() {
    use crate::emission::Emission;

    let root = std::env::temp_dir().join(format!(
        "outflo-checkpoint-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_nanos()
    ));

    std::fs::create_dir(&root).unwrap();

    let path = root.join("emissions.bin");
    let checkpoint = root.join("index.bin");
    let bytes = b"ABCDEFGHI";

    let mut log = ReferenceLog::create(&path).unwrap();

    log.persist(
        &Emission::new(1, b"first", bytes), &[bytes]
    ).unwrap();

    let before = super::integrity::physical(
        &mut log.file
    ).unwrap();

    log.checkpoint_index(&checkpoint, 1024).unwrap();

    let after = super::integrity::physical(
        &mut log.file
    ).unwrap();

    assert_eq!(before, after);
    assert_eq!(std::fs::metadata(&checkpoint).unwrap().len(), 88);

    let mut input = open_reader(&checkpoint).unwrap();

    let (locations, known) = index::read(
        &mut input, after, 1024,
    ).unwrap();

    assert_eq!(locations.records, log.locations.records);
    assert_eq!(locations.literals, log.locations.literals);
    assert_eq!(known, log.known);

    assert!(log.checkpoint_index(&checkpoint, 1024).is_err());

    assert_eq!(
        log.persist(
            &Emission::new(2, b"second", bytes), &[bytes]
        ).unwrap(),
        (1, 9)
    );

    let current = super::integrity::physical(
        &mut log.file
    ).unwrap();

    assert!(index::read(
        &mut input, current, 1024,
    ).is_err());

    drop(input);
    drop(log);

    assert_eq!(read_log(&path, 1024).unwrap().len(), 2);

    std::fs::remove_dir_all(root).unwrap();
}

impl ReferenceLog {
    pub fn checkpoint_index(
        &mut self,
        destination: &Path,
        max_bytes: usize,
    ) -> io::Result<()> {
        use std::io::{Seek, SeekFrom};

        self.next_identity()?;

        if !self.checksummed {
            return Err(io::Error::other(
                "Index checkpoint requires integrity protection"
            ));
        }

        let resume = self.file.stream_position()?;

        let verified: io::Result<(u64, u64)> = (|| {
            let before = super::integrity::physical(&mut self.file)?;
            let mut known = ReferenceIndex::new();

            let (_, next, locations) = scan_log(
                &mut self.file, max_bytes,
                Some(&mut known), None, None,
            )?;

            let after = super::integrity::physical(&mut self.file)?;

            if before != after
                || next != self.next_identity
                || resume != after.0
                || locations.records != self.locations.records
                || locations.literals != self.locations.literals
                || known != self.known
            {
                return Err(io::Error::other(
                    "Index checkpoint verification mismatch"
                ));
            }

            Ok(after)
        })();

        if let Err(error) = self.file.seek(SeekFrom::Start(resume)) {
            self.healthy = false;
            return Err(error);
        }

        let physical = match verified {
            Ok(value) => value,
            Err(error) => {
                self.healthy = false;
                return Err(error);
            }
        };

        index::publish(destination, |output| {
            index::write(
                output, physical,
                &self.locations, &self.known,
            )
        })
    }
}

#[cfg(test)]
#[test]
fn persistent_index_reuse_and_fallback() {
    use crate::emission::Emission;

    let root = std::env::temp_dir().join(format!(
        "outflo-index-reuse-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_nanos()
    ));

    std::fs::create_dir(&root).unwrap();

    let path = root.join("emissions.bin");
    let checkpoint = root.join("index.bin");
    let missing = root.join("missing.bin");
    let bytes = b"ABCDEFGHI";

    let mut log = ReferenceLog::create(&path).unwrap();

    log.persist(
        &Emission::new(1, b"first", bytes), &[bytes]
    ).unwrap();

    log.checkpoint_index(&checkpoint, 1024).unwrap();
    drop(log);

    let original_index = std::fs::read(&checkpoint).unwrap();

    let (mut log, reused) = ReferenceLog::open_with_index(
        &path, &checkpoint, 1024, 1024,
    ).unwrap();

    assert!(reused);
    assert_eq!(log.next_identity().unwrap(), 2);

    assert_eq!(
        log.read_indexed(1, 1024).unwrap(),
        Some((b"first".to_vec(), bytes.to_vec()))
    );

    drop(log);

    let (_, reused) = ReferenceLog::open_with_index(
        &path, &missing, 1024, 1024,
    ).unwrap();

    assert!(!reused);

    let mut corrupted = original_index.clone();
    *corrupted.last_mut().unwrap() ^= 1;

    std::fs::write(&checkpoint, &corrupted).unwrap();

    let (log, reused) = ReferenceLog::open_with_index(
        &path, &checkpoint, 1024, 1024,
    ).unwrap();

    assert!(!reused);
    drop(log);

    std::fs::write(&checkpoint, &original_index).unwrap();

    let (mut log, reused) = ReferenceLog::open_with_index(
        &path, &checkpoint, 1024, 1024,
    ).unwrap();

    assert!(reused);

    assert_eq!(
        log.persist(
            &Emission::new(2, b"second", bytes), &[bytes]
        ).unwrap(),
        (1, 9)
    );

    drop(log);

    let (mut log, reused) = ReferenceLog::open_with_index(
        &path, &checkpoint, 1024, 1024,
    ).unwrap();

    assert!(!reused);
    assert_eq!(log.next_identity().unwrap(), 3);

    log.checkpoint_index(&missing, 1024).unwrap();
    drop(log);

    let mut damaged = std::fs::read(&path).unwrap();
    assert_eq!(damaged[30], b'A');
    damaged[30] ^= 1;

    std::fs::write(&path, damaged).unwrap();

    assert!(ReferenceLog::open_with_index(
        &path, &missing, 1024, 1024,
    ).is_err());

    std::fs::remove_dir_all(root).unwrap();
}

impl ReferenceLog {
    pub fn open_or_checkpoint(
        path: &Path,
        checkpoint: &Path,
        max_bytes: usize,
        max_index_bytes: usize,
    ) -> io::Result<(Self, std::path::PathBuf, bool)> {
        let (mut log, reused) = Self::open_with_index(
            path, checkpoint, max_bytes, max_index_bytes,
        )?;

        if reused {
            return Ok((log, checkpoint.to_path_buf(), true));
        }

        let candidates: usize =
            log.known.values().map(Vec::len).sum();

        let size = index::encoded_size(
            log.locations.records.len() as u64,
            log.locations.literals.len() as u64,
            candidates as u64,
        )?;

        if size > max_index_bytes as u64 {
            return Err(io::Error::other(
                "Checkpoint exceeds index allowance"
            ));
        }

        let parent = checkpoint.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));

        let generation = parent.join(format!(
            "outflo-index-{}-{}.bin",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(io::Error::other)?
                .as_nanos()
        ));

        log.checkpoint_index(&generation, max_bytes)?;

        Ok((log, generation, false))
    }
}

#[cfg(test)]
#[test]
fn regenerates_outdated_checkpoints() {
    use crate::emission::Emission;

    let root = std::env::temp_dir().join(format!(
        "outflo-regeneration-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_nanos()
    ));

    std::fs::create_dir(&root).unwrap();

    let path = root.join("emissions.bin");
    let missing = root.join("missing.bin");
    let bytes = b"ABCDEFGHI";

    let mut log = ReferenceLog::create(&path).unwrap();
    log.persist(
        &Emission::new(1, b"first", bytes), &[bytes]
    ).unwrap();
    drop(log);

    let (log, first, reused) = ReferenceLog::open_or_checkpoint(
        &path, &missing, 1024, 1024,
    ).unwrap();

    assert!(!reused);
    assert!(first.exists());
    drop(log);

    let original = std::fs::read(&first).unwrap();

    let (mut log, current, reused) =
        ReferenceLog::open_or_checkpoint(
            &path, &first, 1024, 1024,
        ).unwrap();

    assert!(reused);
    assert_eq!(current, first);

    log.persist(
        &Emission::new(2, b"second", bytes), &[bytes]
    ).unwrap();
    drop(log);

    let (log, second, reused) =
        ReferenceLog::open_or_checkpoint(
            &path, &first, 1024, 1024,
        ).unwrap();

    assert!(!reused);
    assert_ne!(first, second);
    assert_eq!(log.next_identity().unwrap(), 3);
    drop(log);

    assert_eq!(std::fs::read(&first).unwrap(), original);

    let (mut log, current, reused) =
        ReferenceLog::open_or_checkpoint(
            &path, &second, 1024, 1024,
        ).unwrap();

    assert!(reused);
    assert_eq!(current, second);

    assert_eq!(
        log.read_indexed(2, 1024).unwrap(),
        Some((b"second".to_vec(), bytes.to_vec()))
    );

    drop(log);
    std::fs::remove_dir_all(root).unwrap();
}



#[cfg(test)]
#[test]
fn preserves_admission_and_retrieval_boundaries() {
    use crate::emission::Emission;

    let path = std::env::temp_dir().join(format!(
        "outflo-capacity-{}.bin",
        std::process::id()
    ));

    let bytes = b"ABCDEFGHI";
    let mut log = ReferenceLog::create(&path).unwrap();

    log.persist(
        &Emission::new(1, b"", b""), &[]
    ).unwrap();

    let before = super::integrity::physical(
        &mut log.file
    ).unwrap();

    assert!(log.persist(
        &Emission::new(2, b"abc", bytes),
        &[&bytes[..6], &bytes[5..]],
    ).is_err());

    assert_eq!(log.next_identity().unwrap(), 2);

    assert_eq!(
        super::integrity::physical(&mut log.file).unwrap(),
        before
    );

    log.persist(
        &Emission::new(2, b"abc", bytes), &[bytes]
    ).unwrap();

    assert!(log.read_indexed(2, 11).is_err());

    assert_eq!(
        log.read_indexed(2, 12).unwrap(),
        Some((b"abc".to_vec(), bytes.to_vec()))
    );

    assert_eq!(
        log.read_indexed(1, 0).unwrap(),
        Some((Vec::new(), Vec::new()))
    );

    drop(log);

    assert!(ReferenceLog::open(&path, 8).is_err());

    let log = ReferenceLog::open(&path, 9).unwrap();
    assert_eq!(log.next_identity().unwrap(), 3);

    drop(log);
    std::fs::remove_file(path).unwrap();
}
