// ==========================================================
// OUTFLŌ — RECEIVING
//
// File: receiving/src/close.rs
// Scope: Authorized Close participation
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
// Outflō — Receiving Close
//
// ==========================================================

use std::io;
use std::path::Path;

use crate::{action, record::Transition};
use crate::action::ActionReceipt;

pub fn participate(
    path: &Path,
    identity: u64,
) -> io::Result<ActionReceipt> {
    action::participate(path, identity, Transition::Close)
}
