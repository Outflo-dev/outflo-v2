// OUTFLŌ — RECEIVING
// Owner: JSON presentation

use std::io;
use std::path::Path;

use crate::model;

pub fn execute(
    path: &Path,
    timezone: &str,
    locale: &str,
) -> io::Result<()> {
    let population = model::load(path, timezone, locale)?;

    serde_json::to_writer(
        io::stdout().lock(),
        &population,
    ).map_err(io::Error::other)?;

    println!();

    Ok(())
}
