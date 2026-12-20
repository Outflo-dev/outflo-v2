// OUTFLŌ — RECEIVING
// Owner: Display-ready population model

use std::io;
use std::path::Path;

use serde::Serialize;
use outflo::persistence::referenced::ReferenceLog;

use crate::{
    human,
    interval,
    population,
    read,
    record,
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PopulationView {
    pub total: usize,
    pub open: usize,
    pub completed: usize,
    pub timezone: String,
    pub locale: String,
    pub records: Vec<OccurrenceView>,
    pub verification: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OccurrenceView {
    pub identity: String,
    pub stop_identity: Option<String>,
    pub status: &'static str,
    pub start: String,
    pub stop: Option<String>,
    pub start_coordinate: String,
    pub stop_coordinate: Option<String>,
    pub elapsed: Option<String>,
    pub elapsed_outfloseconds: Option<String>,
}

pub fn load(
    path: &Path,
    timezone: &str,
    locale: &str,
) -> io::Result<PopulationView> {
    let mut persistence =
        ReferenceLog::open(path, record::MAX_BYTES)?;

    let population = population::collect(&mut persistence)?;

    let total = population.len();

    let completed = population.values()
        .filter(|item| item.closed.is_some())
        .count();

    let open = population.values()
        .filter(|item| item.closed.is_none())
        .count();

    let mut records = Vec::with_capacity(total);

    for (identity, occurrence) in population {
        if occurrence.closed.is_some() {
            let completed = interval::compose(
                identity,
                occurrence,
            )?;

            let interval = completed.interval;

            records.push(OccurrenceView {
                identity: identity.to_string(),
                stop_identity: Some(
                    completed.stop_identity.to_string()
                ),
                status: "COMPLETED",
                start: human::civil(
                    interval.start(), timezone, locale
                )?,
                stop: Some(human::civil(
                    interval.end(), timezone, locale
                )?),
                start_coordinate:
                    interval.start().coordinate().to_string(),
                stop_coordinate: Some(
                    interval.end().coordinate().to_string()
                ),
                elapsed: Some(human::duration_text(
                    interval.duration()
                )?),
                elapsed_outfloseconds: Some(
                    interval.duration().outfloseconds().to_string()
                ),
            });
        } else {
            let instant = read::resolve(occurrence.opened)?;

            records.push(OccurrenceView {
                identity: identity.to_string(),
                stop_identity: None,
                status: "OPEN",
                start: human::civil(instant, timezone, locale)?,
                stop: None,
                start_coordinate: instant.coordinate().to_string(),
                stop_coordinate: None,
                elapsed: None,
                elapsed_outfloseconds: None,
            });
        }
    }

    Ok(PopulationView {
        total,
        open,
        completed,
        timezone: timezone.to_string(),
        locale: locale.to_string(),
        records,
        verification: "Match",
    })
}
