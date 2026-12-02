// OUTFLŌ — EARTH
// Owner: Source acquisition

use std::io;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SOURCE: &str =
    "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_hour.geojson";

pub struct SourceInformation {
    pub information: Vec<u8>,
    pub provenance: Vec<u8>,
}

pub fn receive() -> io::Result<SourceInformation> {
    let response = Command::new("curl.exe")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--max-time", "30",
            SOURCE,
        ])
        .output()?;

    let captured = SystemTime::now();

    if !response.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&response.stderr).into_owned()
        ));
    }

    let unix_ms = captured.duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_millis();

    let provenance = format!(
        "source={SOURCE}\ncapture_completed_unix_ms={unix_ms}\n"
    ).into_bytes();

    Ok(SourceInformation {
        information: response.stdout,
        provenance,
    })
}
