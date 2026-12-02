// OUTFLŌ — EARTH
// Owner: Earth participation

mod source;

use outflo::diagnostics::observe_admission;
use outflo::persistence::binary::BinaryPersistence;
use std::{env, io};
use std::time::Instant;

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1)
        .ok_or_else(|| io::Error::other(
            "Expected an output persistence path"
        ))?;

    let start = Instant::now();
    let received = source::receive()?;
    let acquisition_elapsed = start.elapsed();

    let mut persistence = BinaryPersistence::create(&path)?;

    let (result, diagnostics) = observe_admission(
        &received.information,
        &received.provenance,
        &mut persistence,
    );

    let identity = result?;
    drop(persistence);

    let start = Instant::now();

    let mut persistence = BinaryPersistence::open(&path)?;

    let recovered = persistence.read_emission(
        identity,
        received.information.len() + received.provenance.len(),
    )?.ok_or_else(|| io::Error::other("Emission missing"))?;

    let retrieval_elapsed = start.elapsed();

    assert_eq!(recovered.0, received.provenance);
    assert_eq!(recovered.1, received.information);

    println!("=== EARTH — EMISSION ===");
    println!("Identity: {identity}");
    println!("Information bytes: {}", received.information.len());
    println!("Exact preservation: PASS");

    println!("\n=== DIAGNOSTICS ===");
    println!("Source acquisition: {acquisition_elapsed:?}");
    println!("Reopen and retrieval: {retrieval_elapsed:?}");
    println!("{diagnostics:#?}");
    println!("Logical bytes added: {:?}", diagnostics.logical_bytes_added());
    println!("CPU expenditure: {:?}", diagnostics.cpu_elapsed());

    Ok(())
}
