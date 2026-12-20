// OUTFLŌ — RECEIVING
// Owner: Human Time presentation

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

use crate::interval;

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
    start: u64,
    timezone: &str,
    locale: &str,
) -> io::Result<()> {
    let completed = interval::recover(path, start)?;
    let interval = completed.interval;
    let duration = interval.duration();

    let opening = civil(
        interval.start(), timezone, locale
    )?;

    let closing = civil(
        interval.end(), timezone, locale
    )?;

    let elapsed = duration_text(duration)?;

    println!("=== RECEIVING HUMAN TIME ===");
    println!("Identity: {}", completed.start_identity);
    println!("Stop identity: {}", completed.stop_identity);
    println!("Timezone: {timezone}");
    println!("Locale: {locale}");
    println!("Calendar: Gregorian");
    println!("Start: {opening}");
    println!("Stop: {closing}");
    println!("Elapsed: {elapsed}");
    println!(
        "Elapsed Outfloseconds: {}",
        duration.outfloseconds()
    );
    println!("Source observation resolution: milliseconds");
    println!("Civil verification: Match");
    println!("Exact duration recovery: PASS");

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
