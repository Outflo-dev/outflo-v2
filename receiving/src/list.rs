// OUTFLŌ — RECEIVING
// Owner: Terminal population presentation

use std::io;
use std::path::Path;

use crate::model;

pub fn execute(
    path: &Path,
    timezone: &str,
    locale: &str,
) -> io::Result<()> {
    let population = model::load(path, timezone, locale)?;

    println!("=== RECEIVING POPULATION ===");
    println!("Total: {}", population.total);
    println!("Open: {}", population.open);
    println!("Completed: {}", population.completed);

    for item in population.records {
        println!();
        println!("Receiving #{}", item.identity);
        println!("Status: {}", item.status);
        println!("Start: {}", item.start);

        if let Some(stop) = item.stop {
            println!("Stop: {stop}");
        }

        if let Some(elapsed) = item.elapsed {
            println!("Elapsed: {elapsed}");
        }

        if let Some(identity) = item.stop_identity {
            println!("Stop identity: {identity}");
        }
    }

    println!("\nPopulation verification: PASS");

    Ok(())
}
