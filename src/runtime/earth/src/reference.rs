use outflo::persistence::referenced::{write_pair, read_pair};
use std::{fs, io};
use std::path::Path;
use std::time::Instant;

pub fn run() -> io::Result<()> {
    let directory = Path::new(
        "../outflo-native-earth/emission-hasBdF"
    );

    let original = fs::read(directory.join("emission.bin"))?;
    let destination = directory.join("referenced.bin");

    assert_eq!(original.len(), 234623);

    let (daily, hourly) = original.split_at(223441);

    let start = Instant::now();
    let daily_parts = super::features(&daily[137..])?;
    let hourly_parts = super::features(&hourly[138..])?;
    println!("Extraction: {:?}", start.elapsed());

    let start = Instant::now();
    let (count, repeated) = write_pair(
        &destination, daily, hourly,
        &daily_parts, &hourly_parts,
    )?;
    println!("Persistence: {:?}", start.elapsed());

    let start = Instant::now();
    let recovered = read_pair(&destination, original.len())?;
    println!("Recovery: {:?}", start.elapsed());

    assert_eq!(recovered, original);

    println!("Original bytes: {}", original.len());
    println!("Persisted bytes: {}", fs::metadata(&destination)?.len());
    println!("Referenced observations: {count}");
    println!("Referenced bytes: {repeated}");
    println!("Exact reconstruction: PASS");

    Ok(())
}
