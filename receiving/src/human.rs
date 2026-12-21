/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: receiving/src/human.rs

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
   Outflō — Receiving Human Time

   ========================================================== */

use std::io;
use std::path::Path;

use outflo::derivation::time::{
    Instant,
    quantity::{FixedUnit, Rounding},
    resolution::{
        calendar::*,
        localization::*,
    },
};

use outflo::diagnostics::time::{
    observe_localization,
    observe_localized_verification,
};

use outflo::verification::Verdict;

use crate::model;

pub fn civil(
    instant: Instant,
    timezone: &str,
    locale: &str,
) -> io::Result<String> {
    let (result, _) = observe_localization(
        instant,
        CalendarKind::Gregorian,
        timezone,
        locale,
        RepresentationLength::Medium,
    );

    let representation = result.map_err(|error| {
        io::Error::other(format!("{error:?}"))
    })?;

    let (verdict, _) = observe_localized_verification(
        instant,
        &representation,
    );

    if verdict != Verdict::Match {
        return Err(io::Error::other(
            "Human Time verification failed"
        ));
    }

    Ok(representation.text.to_string())
}


pub fn execute(
    path: &Path,
    identity: u64,
    timezone: &str,
    locale: &str,
) -> io::Result<()> {
    let population = model::load(path, timezone, locale)?;

    let record = population.records.iter()
        .find(|record| record.identity == identity.to_string())
        .ok_or_else(|| io::Error::other("Truck not found"))?;

    serde_json::to_writer_pretty(io::stdout().lock(), record)
        .map_err(io::Error::other)?;

    println!();
    Ok(())
}

pub fn duration_text(
    duration: outflo::derivation::time::quantity::Duration,
) -> io::Result<String> {
    let mixed = duration.decompose_fixed(&[
        FixedUnit::Hour,
        FixedUnit::Minute,
    ]).map_err(|error| {
        io::Error::other(format!("{error:?}"))
    })?;

    let recovered = mixed.recover()
        .map_err(|error| io::Error::other(format!("{error:?}")))?;

    if recovered != duration {
        return Err(io::Error::other(
            "Mixed duration recovery failed"
        ));
    }

    let components = mixed.components();

    let remainder_ns = mixed.remainder()
        .rounded(Rounding::NearestTiesEven)
        .map_err(|error| io::Error::other(format!("{error:?}")))?;

    // Formatting only. Canonical decomposition and
    // rounding were performed by the Machine.
    let remainder = std::time::Duration::from_nanos(
        u64::try_from(remainder_ns)
            .map_err(io::Error::other)?
    );

    Ok(format!(
        "{}h {}m {:?}",
        components[0].count,
        components[1].count,
        remainder
    ))
}

pub fn day(instant: Instant, timezone: &str) -> io::Result<String> {
    use outflo::derivation::time::resolution::civil::
        project_civil_nearest_nanosecond;

    let date = project_civil_nearest_nanosecond(
        instant, CalendarKind::Gregorian, timezone,
    ).map_err(|error| io::Error::other(format!("{error:?}")))?
        .clock.date;

    Ok(format!(
        "{:04}-{:02}-{:02}",
        date.extended_year,
        date.month_number,
        date.day,
    ))
}

pub fn clock(
    duration: outflo::derivation::time::quantity::Duration,
) -> io::Result<String> {
    let mixed = duration.decompose_fixed(&[
        FixedUnit::Hour,
        FixedUnit::Minute,
        FixedUnit::Second,
    ]).map_err(|error| io::Error::other(format!("{error:?}")))?;

    if mixed.recover()
        .map_err(|error| io::Error::other(format!("{error:?}")))?
        != duration
    {
        return Err(io::Error::other("Duration recovery mismatch"));
    }

    let c = mixed.components();

    Ok(format!(
        "{:02}:{:02}:{:02}",
        c[0].count,
        c[1].count,
        c[2].count,
    ))
}
