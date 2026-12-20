// OUTFLŌ — RECEIVING
// Owner: Occurrence association within the population

use std::collections::BTreeMap;
use std::io;

use outflo::persistence::referenced::ReferenceLog;

use crate::{read, record::Record};

pub struct Occurrence {
    pub opened: i64,
    pub closed: Option<(u64, i64)>,
}

pub fn collect(
    persistence: &mut ReferenceLog,
) -> io::Result<BTreeMap<u64, Occurrence>> {
    let mut population = BTreeMap::<u64, Occurrence>::new();

    let next = persistence.next_identity()?;

    for identity in 1..next {
        let (record, _) = read::recover(
            persistence,
            identity,
        )?;

        match record {
            Record::Start { observed } => {
                population.insert(
                    identity,
                    Occurrence {
                        opened: observed,
                        closed: None,
                    },
                );
            }

            Record::Stop { start, observed } => {
                let occurrence = population.get_mut(&start)
                    .ok_or_else(|| io::Error::other(
                        "Stop has no preceding Start"
                    ))?;

                if occurrence.closed.is_some() {
                    return Err(io::Error::other(
                        "Multiple Stops for one Start"
                    ));
                }

                if observed < occurrence.opened {
                    return Err(io::Error::other(
                        "Stop observation precedes Start"
                    ));
                }

                occurrence.closed = Some((identity, observed));
            }
        }
    }

    Ok(population)
}

pub fn resolve(
    persistence: &mut ReferenceLog,
    start: u64,
) -> io::Result<Occurrence> {
    collect(persistence)?
        .remove(&start)
        .ok_or_else(|| io::Error::other(
            "Identity is not a Start"
        ))
}
