/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: receiving/src/model.rs

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:08:05.280Z

   Outflō Temporal Coordinate:
     850326375827630592864935453231

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Population Derivation

   ========================================================== */

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde::Serialize;
use outflo::persistence::referenced::ReferenceLog;

use crate::{human, interval, observe, population, read, record};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayView {
    pub day: String,
    pub identities: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PopulationView {
    pub total: usize,
    pub open: usize,
    pub completed: usize,
    pub closed_today: usize,
    pub today: String,
    pub timezone: String,
    pub locale: String,
    pub records: Vec<OccurrenceView>,
    pub open_records: Vec<String>,
    pub closed_days: Vec<DayView>,
    pub verification: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IntervalView {
    pub start_identity: String,
    pub stop_identity: String,
    pub start: String,
    pub stop: String,
    pub start_coordinate: String,
    pub stop_coordinate: String,
    pub elapsed: String,
    pub elapsed_outfloseconds: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OccurrenceView {
    pub identity: String,
    pub ordinal: usize,
    pub title: String,
    pub reference: Option<String>,
    pub legacy: bool,
    pub status: &'static str,
    pub created: String,
    pub first_start: Option<String>,
    pub closed: Option<String>,
    pub closed_day: Option<String>,
    pub receipt_identity: Option<String>,
    pub clock: String,
    pub elapsed: String,
    pub elapsed_outfloseconds: String,
    pub created_coordinate: String,
    pub closed_coordinate: Option<String>,
    pub intervals: Vec<IntervalView>,
    pub event_identities: Vec<String>,
}

pub fn load(
    path: &Path,
    timezone: &str,
    locale: &str,
) -> io::Result<PopulationView> {
    let mut log = ReferenceLog::open(path, record::MAX_BYTES)?;
    let population = population::collect(&mut log)?;

    let now = observe::now()?;
    let today = human::day(read::resolve(now)?, timezone)?;

    let mut records = Vec::with_capacity(population.len());
    let mut open_records = Vec::new();
    let mut days = BTreeMap::<String, Vec<(u64, String)>>::new();

    for (index, (identity, item)) in population.into_iter().enumerate() {
        let id = identity.to_string();
        let ordinal = index + 1;

        let title = item.reference.clone()
            .unwrap_or_else(|| format!("Truck {ordinal}"));

        let creation = read::resolve(item.opened)?;

        let first_start = interval::first_start(&item)
            .map(|(_, observed)| -> io::Result<String> {
                human::civil(read::resolve(observed)?, timezone, locale)
            }).transpose()?;

        let (closed, closed_day, closed_coordinate, receipt_identity) =
            if let Some((close_id, observed)) = item.closed {
                let instant = read::resolve(observed)?;
                let day = human::day(instant, timezone)?;

                days.entry(day.clone()).or_default()
                    .push((close_id, id.clone()));

                (
                    Some(human::civil(instant, timezone, locale)?),
                    Some(day),
                    Some(instant.coordinate().to_string()),
                    (!item.legacy()).then(|| close_id.to_string()),
                )
            } else {
                open_records.push(id.clone());
                (None, None, None, None)
            };

        let duration = interval::active_duration(&item, now)?;
        let mut intervals = Vec::new();

        for session in &item.intervals {
            let t = interval::resolve(session.start.1, session.stop.1)?;

            intervals.push(IntervalView {
                start_identity: session.start.0.to_string(),
                stop_identity: session.stop.0.to_string(),
                start: human::civil(t.start(), timezone, locale)?,
                stop: human::civil(t.end(), timezone, locale)?,
                start_coordinate: t.start().coordinate().to_string(),
                stop_coordinate: t.end().coordinate().to_string(),
                elapsed: human::duration_text(t.duration())?,
                elapsed_outfloseconds: t.duration().outfloseconds().to_string(),
            });
        }

        records.push(OccurrenceView {
            identity: id,
            ordinal,
            title,
            reference: item.reference.clone(),
            legacy: item.legacy(),
            status: item.status(),
            created: human::civil(creation, timezone, locale)?,
            first_start,
            closed,
            closed_day,
            receipt_identity,
            clock: human::clock(duration)?,
            elapsed: human::duration_text(duration)?,
            elapsed_outfloseconds: duration.outfloseconds().to_string(),
            created_coordinate: creation.coordinate().to_string(),
            closed_coordinate,
            intervals,
            event_identities: item.events.iter()
                .map(u64::to_string).collect(),
        });
    }

    open_records.reverse();

    let closed_today = days.get(&today).map_or(0, Vec::len);

    let closed_days = days.into_iter().rev().map(|(day, mut entries)| {
        entries.sort_by(|a, b| b.0.cmp(&a.0));

        DayView {
            day,
            identities: entries.into_iter().map(|(_, id)| id).collect(),
        }
    }).collect();

    Ok(PopulationView {
        total: records.len(),
        open: open_records.len(),
        completed: records.len() - open_records.len(),
        closed_today,
        today,
        timezone: timezone.to_string(),
        locale: locale.to_string(),
        records,
        open_records,
        closed_days,
        verification: "Match",
    })
}
