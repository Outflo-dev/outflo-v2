// ==========================================================
// OUTFLŌ — RECEIVING
//
// File: receiving/src/population.rs
// Scope: Independent occurrence reconstruction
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
// Outflō — Receiving Population
//
// ==========================================================

use std::collections::BTreeMap;
use std::io;

use outflo::persistence::referenced::ReferenceLog;

use crate::{read, record::{Record, Transition}};

#[derive(Debug, Clone, Copy)]
pub struct ReceivingInterval {
    pub start: (u64, i64),
    pub stop: (u64, i64),
}

pub struct Occurrence {
    pub reference: Option<String>,
    pub opened: i64,
    pub active: Option<(u64, i64)>,
    pub intervals: Vec<ReceivingInterval>,
    pub closed: Option<(u64, i64)>,
    pub last_observed: i64,
    pub events: Vec<u64>,
}

impl Occurrence {
    pub fn new(
        identity: u64,
        observed: i64,
        reference: Option<String>,
    ) -> Self {
        let active = reference.is_none()
            .then_some((identity, observed));

        Self {
            reference,
            opened: observed,
            active,
            intervals: Vec::new(),
            closed: None,
            last_observed: observed,
            events: vec![identity],
        }
    }

    pub fn legacy(&self) -> bool {
        self.reference.is_none()
    }

    pub fn status(&self) -> &'static str {
        if self.closed.is_some() {
            "CLOSED"
        } else if self.active.is_some() {
            "RECEIVING"
        } else if self.intervals.is_empty() {
            "READY"
        } else {
            "STOPPED"
        }
    }

    pub fn apply(
        &mut self,
        identity: u64,
        observed: i64,
        transition: Transition,
    ) -> io::Result<()> {
        if self.closed.is_some() {
            return Err(io::Error::other("Truck already closed"));
        }

        if read::resolve(observed)? <
            read::resolve(self.last_observed)?
        {
            return Err(io::Error::other(
                "Observation precedes previous event"
            ));
        }

        if self.legacy() && transition != Transition::Stop {
            return Err(io::Error::other(
                "Legacy occurrence permits only its original Stop"
            ));
        }

        match transition {
            Transition::Start => {
                if self.active.is_some() {
                    return Err(io::Error::other("Truck already receiving"));
                }

                self.active = Some((identity, observed));
            }

            Transition::Stop => {
                let start = self.active.take()
                    .ok_or_else(|| io::Error::other(
                        "Truck is not receiving"
                    ))?;

                self.intervals.push(ReceivingInterval {
                    start,
                    stop: (identity, observed),
                });

                // Preserve historical v1 closure semantics.
                if self.legacy() {
                    self.closed = Some((identity, observed));
                }
            }

            Transition::Close => {
                if self.active.is_some() || self.intervals.is_empty() {
                    return Err(io::Error::other(
                        "Stop receiving before closing truck"
                    ));
                }

                self.closed = Some((identity, observed));
            }
        }

        self.last_observed = observed;
        self.events.push(identity);

        Ok(())
    }
}

pub fn collect(
    persistence: &mut ReferenceLog,
) -> io::Result<BTreeMap<u64, Occurrence>> {
    let mut population = BTreeMap::<u64, Occurrence>::new();

    for identity in 1..persistence.next_identity()? {
        let (record, _) = read::recover(persistence, identity)?;

        match record {
            Record::Start { observed } => {
                population.insert(identity,
                    Occurrence::new(identity, observed, None));
            }

            Record::Create { observed, reference } => {
                let reference = String::from_utf8(reference.to_vec())
                    .map_err(io::Error::other)?;

                population.insert(identity,
                    Occurrence::new(identity, observed, Some(reference)));
            }

            Record::Stop { start, observed } => {
                let item = population.get_mut(&start)
                    .ok_or_else(|| io::Error::other(
                        "Legacy Start not found"
                    ))?;

                if !item.legacy() {
                    return Err(io::Error::other("Record version mismatch"));
                }

                item.apply(identity, observed, Transition::Stop)?;
            }

            Record::Activity { truck, observed, transition } => {
                let item = population.get_mut(&truck)
                    .ok_or_else(|| io::Error::other("Truck not found"))?;

                if item.legacy() {
                    return Err(io::Error::other("Record version mismatch"));
                }

                item.apply(identity, observed, transition)?;
            }
        }
    }

    Ok(population)
}

pub fn resolve(
    persistence: &mut ReferenceLog,
    identity: u64,
) -> io::Result<Occurrence> {
    collect(persistence)?.remove(&identity)
        .ok_or_else(|| io::Error::other("Truck not found"))
}
