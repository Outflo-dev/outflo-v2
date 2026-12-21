// ==========================================================
// OUTFLŌ — LOGISTICS / RECEIVING
//
// File: receiving/src/derivation.rs
// Scope: Receiving population relationships and statistics
//
// PROVENANCE
// Stamped UTC:
//   2026-12-21T00:41:59.125Z
//
// Outflō Temporal Coordinate:
//   850327170419739862112933526902
//
// Reference:
//   1958-01-01 00:00:00 TAI
//
// Source:
//   Outflō Clock Definition v1
//   Rust Machine — verified source observation
//
// OWNERSHIP
// Outflō — Receiving Derivation
//
// ==========================================================

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde::Serialize;

use outflo::derivation::time::{
    Instant,
    quantity::{Duration, FixedUnit},
    resolution::{
        calendar::CalendarKind,
        civil::project_civil_nearest_nanosecond,
    },
};

use outflo::persistence::referenced::ReferenceLog;

use crate::{human, interval, observe, population, read, record};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TemporalValue {
    elapsed: String,
    outfloseconds: String,
}

impl TemporalValue {
    fn resolve(duration: Duration) -> io::Result<Self> {
        Ok(Self {
            elapsed: human::duration_text(duration)?,
            outfloseconds: duration.outfloseconds().to_string(),
        })
    }
}

fn add(total: &mut Duration, value: Duration) -> io::Result<()> {
    *total = total.checked_add(value)
        .ok_or_else(|| io::Error::other("Duration overflow"))?;

    Ok(())
}

// The Machine owns division. Means use the whole
// Outflōsecond quotient; source quantities remain exact.
fn mean(total: Duration, count: usize)
    -> io::Result<Option<TemporalValue>>
{
    if count == 0 {
        return Ok(None);
    }

    let (quotient, _) = total.div_rem(count as u128)
        .ok_or_else(|| io::Error::other("Invalid mean"))?;

    Ok(Some(TemporalValue::resolve(quotient)?))
}

#[derive(Default)]
struct ClosedAggregate {
    closed: usize,
    sessions: usize,
    active: Duration,
    paused: Duration,
    awaiting_close: Duration,
    shortest: Option<Duration>,
    longest: Option<Duration>,
    identities: Vec<String>,
}

impl ClosedAggregate {
    fn include(
        &mut self,
        identity: u64,
        item: &population::Occurrence,
        now: i64,
    ) -> io::Result<()> {
        let (_, closed) = item.closed
            .ok_or_else(|| io::Error::other("Truck remains open"))?;

        let active = interval::active_duration(item, now)?;

        self.closed += 1;
        self.sessions += item.intervals.len();
        self.identities.push(identity.to_string());

        add(&mut self.active, active)?;

        self.shortest = Some(
            self.shortest.map_or(active, |d| d.min(active))
        );

        self.longest = Some(
            self.longest.map_or(active, |d| d.max(active))
        );

        // Paused time belongs between successive sessions.
        for pair in item.intervals.windows(2) {
            let pause = interval::resolve(
                pair[0].stop.1,
                pair[1].start.1,
            )?.duration();

            add(&mut self.paused, pause)?;
        }

        // Final Stop and Close are distinct observations.
        if let Some(last) = item.intervals.last() {
            let waiting = interval::resolve(
                last.stop.1,
                closed,
            )?.duration();

            add(&mut self.awaiting_close, waiting)?;
        }

        Ok(())
    }

    fn view(&self) -> io::Result<ClosedView> {
        Ok(ClosedView {
            closed: self.closed,
            sessions: self.sessions,
            active: TemporalValue::resolve(self.active)?,
            paused: TemporalValue::resolve(self.paused)?,
            awaiting_close: TemporalValue::resolve(
                self.awaiting_close
            )?,
            average_active: mean(self.active, self.closed)?,
            shortest_active: self.shortest
                .map(TemporalValue::resolve).transpose()?,
            longest_active: self.longest
                .map(TemporalValue::resolve).transpose()?,
            identities: self.identities.clone(),
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClosedView {
    closed: usize,
    sessions: usize,
    active: TemporalValue,
    paused: TemporalValue,
    awaiting_close: TemporalValue,
    average_active: Option<TemporalValue>,
    shortest_active: Option<TemporalValue>,
    longest_active: Option<TemporalValue>,
    identities: Vec<String>,
}

#[derive(Default)]
struct DayAggregate {
    closed: ClosedAggregate,
    starts: Vec<(Instant, String)>,
    start_hours: [usize; 24],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DayView {
    day: String,
    started: usize,
    started_identities: Vec<String>,
    start_hours: [usize; 24],
    start_spacing_samples: usize,
    average_start_spacing: Option<TemporalValue>,
    closed: ClosedView,
}

impl DayAggregate {
    fn view(mut self, day: String) -> io::Result<DayView> {
        self.starts.sort_by_key(|item| item.0);

        let mut spacing = Duration::ZERO;

        for pair in self.starts.windows(2) {
            add(
                &mut spacing,
                Duration::between(pair[0].0, pair[1].0),
            )?;
        }

        let count = self.starts.len().saturating_sub(1);

        Ok(DayView {
            day,
            started: self.starts.len(),
            started_identities: self.starts.into_iter()
                .map(|item| item.1).collect(),
            start_hours: self.start_hours,
            start_spacing_samples: count,
            average_start_spacing: mean(spacing, count)?,
            closed: self.closed.view()?,
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DerivationView {
    today: String,
    timezone: String,
    as_of: String,
    as_of_coordinate: String,
    total: usize,
    open: usize,
    ready: usize,
    receiving: usize,
    stopped: usize,
    all_time: ClosedView,
    days: Vec<DayView>,
    verification: &'static str,
}

pub fn execute(
    path: &Path,
    timezone: &str,
    locale: &str,
) -> io::Result<()> {
    let now = observe::now()?;
    let as_of = read::resolve(now)?;
    let today = human::day(as_of, timezone)?;

    let mut log = ReferenceLog::open(path, record::MAX_BYTES)?;
    let population = population::collect(&mut log)?;

    let mut all_time = ClosedAggregate::default();
    let mut days = BTreeMap::<String, DayAggregate>::new();

    // Include today even when no trucks have been received.
    days.entry(today.clone()).or_default();

    let mut ready = 0;
    let mut receiving = 0;
    let mut stopped = 0;

    for (&identity, item) in &population {
        match item.status() {
            "READY" => ready += 1,
            "RECEIVING" => receiving += 1,
            "STOPPED" => stopped += 1,
            "CLOSED" => {},
            _ => return Err(io::Error::other(
                "Unknown occurrence status"
            )),
        }

        // Volume is attributed to the first receiving Start,
        // not Create, Resume, Stop or Close.
        if let Some((_, observed)) = interval::first_start(item) {
            let instant = read::resolve(observed)?;
            let day = human::day(instant, timezone)?;

            let civil = project_civil_nearest_nanosecond(
                instant,
                CalendarKind::Gregorian,
                timezone,
            ).map_err(|error| {
                io::Error::other(format!("{error:?}"))
            })?;

            let hour = (
                u128::from(civil.clock.nanosecond_of_day)
                / FixedUnit::Hour.nanoseconds()
            ) as usize;

            let group = days.entry(day).or_default();

            let bucket = group.start_hours.get_mut(hour)
                .ok_or_else(|| io::Error::other(
                    "Civil hour outside domain"
                ))?;

            *bucket += 1;

            group.starts.push((
                instant,
                identity.to_string(),
            ));
        }

        // Completed-truck statistics belong to the actual
        // civil closure day, preserving the whole occurrence.
        if let Some((_, observed)) = item.closed {
            let day = human::day(
                read::resolve(observed)?,
                timezone,
            )?;

            all_time.include(identity, item, now)?;

            days.entry(day).or_default()
                .closed.include(identity, item, now)?;
        }
    }

    let days = days.into_iter().rev()
        .map(|(day, group)| group.view(day))
        .collect::<io::Result<Vec<_>>>()?;

    let result = DerivationView {
        today,
        timezone: timezone.to_string(),
        as_of: human::civil(as_of, timezone, locale)?,
        as_of_coordinate: as_of.coordinate().to_string(),
        total: population.len(),
        open: ready + receiving + stopped,
        ready,
        receiving,
        stopped,
        all_time: all_time.view()?,
        days,
        verification: "Match",
    };

    serde_json::to_writer(io::stdout().lock(), &result)
        .map_err(io::Error::other)?;

    println!();

    Ok(())
}
