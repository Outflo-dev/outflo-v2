mod reference_live;
mod reference;
mod source;

use outflo::diagnostics::observe_admission;
use outflo::diagnostics::redundancy::exact_overlap;
use outflo::persistence::referenced::ReferenceLog;

use std::{env, io};
use std::time::Instant;

// Identify original USGS feature boundaries without
// reserializing or altering their information.
fn features(bytes: &[u8]) -> io::Result<Vec<&[u8]>> {
    let marker = b"\"features\":[";

    let offset = bytes.windows(marker.len())
        .position(|window| window == marker)
        .ok_or_else(|| io::Error::other("Missing features"))?
        + marker.len();

    let mut records = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut string = false;
    let mut escaped = false;

    for (i, &byte) in bytes.iter().enumerate().skip(offset) {
        if string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                string = false;
            }
            continue;
        }

        match byte {
            b'{' => {
                if depth == 0 {
                    start = i;
                }
                depth += 1;
            }
            b'}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    records.push(&bytes[start..=i]);
                }
            }
            b'"' if depth > 0 => string = true,
            b']' if depth == 0 => return Ok(records),
            b',' | b' ' | b'\r' | b'\n' | b'\t' => {},
            _ if depth == 0 => {
                return Err(io::Error::other(
                    "Unexpected feature boundary"
                ));
            }
            _ => {}
        }
    }

    Err(io::Error::other("Incomplete features"))
}

fn main() -> io::Result<()> {
    if env::args().nth(1).as_deref() == Some("--read") { return reference_live::retrieve(); }
    if env::args().nth(1).as_deref() == Some("--live") { return reference_live::run(); }
    if env::args().nth(1).as_deref() == Some("--reference") { return reference::run(); }
    let path = env::args_os().nth(1)
        .ok_or_else(|| io::Error::other("Missing output path"))?;

    let mut persistence = ReferenceLog::create(std::path::Path::new(&path))?;
    let mut received_records = Vec::new();

    for feed in ["all_day", "all_hour"] {
        let url = format!(
            "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/{feed}.geojson"
        );

        let start = Instant::now();
        let received = source::receive(&url)?;
        let acquisition = start.elapsed();

        let (result, diagnostics) = observe_admission(
            &received.information,
            &received.provenance,
            &mut persistence,
        );

        let identity = result?;

        println!("\n=== {feed} ===");
        println!("Identity: {identity}");
        println!("Acquisition: {acquisition:?}");
        println!("{diagnostics:#?}");

        received_records.push((identity, received));
    }

    drop(persistence);

    let mut persistence = ReferenceLog::open(std::path::Path::new(&path), 64 * 1024 * 1024)?;
    let mut recovered_records = Vec::new();

    for (identity, received) in received_records {
        let (provenance, information) = persistence.read_indexed(
            identity,
            received.information.len() + received.provenance.len(),
        )?.ok_or_else(|| io::Error::other("Missing Emission"))?;

        assert_eq!(provenance, received.provenance);
        assert_eq!(information, received.information);

        println!("Emission {identity}: exact recovery PASS");

        recovered_records.push(information);
    }

    let start = Instant::now();

    let daily = features(&recovered_records[0])?;
    let hourly = features(&recovered_records[1])?;

    let extraction_elapsed = start.elapsed();

    let start = Instant::now();
    let (count, bytes) = exact_overlap(&daily, &hourly);
    let comparison_elapsed = start.elapsed();

    println!("\n=== MACHINE REDUNDANCY ===");
    println!("Daily observations: {}", daily.len());
    println!("Hourly observations: {}", hourly.len());
    println!("Identical observations: {count}");
    println!("Repeated bytes: {bytes}");
    println!("Repeated bits: {}", bytes * 8);
    println!("Extraction: {extraction_elapsed:?}");
    println!("Comparison: {comparison_elapsed:?}");

    Ok(())
}
