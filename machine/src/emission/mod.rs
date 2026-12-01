// OUTFLŌ — THE MACHINE
// Owner: Emission

pub struct Emission<'a> {
    identity: u64,
    provenance: &'a [u8],
    information: &'a [u8],
}

impl<'a> Emission<'a> {
    pub(crate) fn new(
        identity: u64,
        provenance: &'a [u8],
        information: &'a [u8],
    ) -> Self {
        Self {
            identity,
            provenance,
            information,
        }
    }

    pub fn identity(&self) -> u64 {
        self.identity
    }

    pub fn provenance(&self) -> &[u8] {
        self.provenance
    }

    pub fn information(&self) -> &[u8] {
        self.information
    }
}
