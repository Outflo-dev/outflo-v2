// OUTFLŌ — THE MACHINE
// Owner: Binary persistence

use crate::emission::Emission;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

const HEADER_BYTES: u64 = 16;

struct RecordHeader {
    identity: u64,
    provenance_length: u32,
    information_length: u32,
}

impl RecordHeader {
    fn payload_length(&self) -> u64 {
        u64::from(self.provenance_length)
            + u64::from(self.information_length)
    }
}

pub struct BinaryPersistence {
    file: File,
    next_identity: u64,
    healthy: bool,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn incomplete(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::UnexpectedEof, message)
}

fn read_header(
    file: &mut File,
    end: u64,
) -> io::Result<Option<RecordHeader>> {
    let position = file.stream_position()?;

    let remaining = end.checked_sub(position)
        .ok_or_else(|| invalid("Invalid file position"))?;

    if remaining == 0 {
        return Ok(None);
    }

    if remaining < HEADER_BYTES {
        return Err(incomplete("Incomplete Emission header"));
    }

    let mut bytes = [0u8; 16];
    file.read_exact(&mut bytes)?;

    let header = RecordHeader {
        identity: u64::from_le_bytes(
            bytes[..8].try_into().unwrap()
        ),
        provenance_length: u32::from_le_bytes(
            bytes[8..12].try_into().unwrap()
        ),
        information_length: u32::from_le_bytes(
            bytes[12..16].try_into().unwrap()
        ),
    };

    if header.payload_length() > remaining - HEADER_BYTES {
        return Err(incomplete("Incomplete Emission payload"));
    }

    Ok(Some(header))
}

fn read_bytes(
    file: &mut File,
    length: usize,
) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();

    bytes.try_reserve_exact(length)
        .map_err(io::Error::other)?;

    bytes.resize(length, 0);
    file.read_exact(&mut bytes)?;

    Ok(bytes)
}

impl BinaryPersistence {
    pub(crate) fn logical_len(&self) -> io::Result<u64> {
        Ok(self.file.metadata()?.len())
    }

    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)?;

        Ok(Self {
            file,
            next_identity: 1,
            healthy: true,
        })
    }

    /// Reopen existing storage without modifying its contents.
    /// Refuse incomplete or structurally invalid records.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;

        let end = file.metadata()?.len();
        let mut next_identity = 1u64;

        while let Some(header) = read_header(&mut file, end)? {
            if header.identity != next_identity {
                return Err(invalid(
                    "Invalid Emission identity sequence"
                ));
            }

            file.seek(SeekFrom::Current(
                header.payload_length() as i64
            ))?;

            next_identity = next_identity.checked_add(1)
                .ok_or_else(|| invalid(
                    "Identity capacity exhausted"
                ))?;
        }

        Ok(Self {
            file,
            next_identity,
            healthy: true,
        })
    }

    pub(crate) fn next_identity(&self) -> io::Result<u64> {
        if !self.healthy {
            return Err(io::Error::other(
                "Persistence requires recovery",
            ));
        }

        Ok(self.next_identity)
    }

    /// Retrieve provenance and original information.
    /// The caller supplies a maximum combined allocation.
    pub fn read_emission(
        &mut self,
        identity: u64,
        max_bytes: usize,
    ) -> io::Result<Option<(Vec<u8>, Vec<u8>)>> {
        let next = self.next_identity()?;

        if identity == 0 || identity >= next {
            return Ok(None);
        }

        self.file.seek(SeekFrom::Start(0))?;
        let end = self.file.metadata()?.len();
        let mut expected_identity = 1u64;

        while let Some(header) =
            read_header(&mut self.file, end)?
        {
            if header.identity != expected_identity {
                return Err(invalid(
                    "Invalid Emission identity sequence"
                ));
            }

            if header.identity == identity {
                if header.payload_length() > max_bytes as u64 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "Emission exceeds retrieval budget",
                    ));
                }

                let provenance = read_bytes(
                    &mut self.file,
                    header.provenance_length as usize,
                )?;

                let information = read_bytes(
                    &mut self.file,
                    header.information_length as usize,
                )?;

                return Ok(Some((provenance, information)));
            }

            self.file.seek(SeekFrom::Current(
                header.payload_length() as i64
            ))?;

            expected_identity = expected_identity.checked_add(1)
                .ok_or_else(|| invalid(
                    "Identity capacity exhausted"
                ))?;
        }

        Err(invalid("Expected Emission missing"))
    }

    pub(crate) fn persist(
        &mut self,
        emission: &Emission<'_>,
    ) -> io::Result<()> {
        let identity = self.next_identity()?;

        if emission.identity() != identity {
            return Err(io::Error::other(
                "Unexpected Emission identity",
            ));
        }

        let next = identity.checked_add(1)
            .ok_or_else(|| io::Error::other(
                "Identity capacity exhausted",
            ))?;

        let provenance_length =
            u32::try_from(emission.provenance().len())
                .map_err(io::Error::other)?;

        let information_length =
            u32::try_from(emission.information().len())
                .map_err(io::Error::other)?;

        self.healthy = false;

        // Retrieval may have moved the file cursor.
        // Always append at the physical end.
        self.file.seek(SeekFrom::End(0))?;

        self.file.write_all(&identity.to_le_bytes())?;

        self.file.write_all(
            &provenance_length.to_le_bytes()
        )?;

        self.file.write_all(
            &information_length.to_le_bytes()
        )?;

        self.file.write_all(emission.provenance())?;
        self.file.write_all(emission.information())?;

        self.file.sync_all()?;

        self.next_identity = next;
        self.healthy = true;

        Ok(())
    }
}
