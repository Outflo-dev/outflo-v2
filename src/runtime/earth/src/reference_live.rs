use outflo::diagnostics::process_resources;
use outflo::acceptance::accept_bytes;
use outflo::admission::admit_authorized;
use outflo::persistence::referenced::ReferenceLog;
use std::{env, fs, io};
use std::path::PathBuf;
use std::time::Instant;

pub fn run() -> io::Result<()> {
    let path = PathBuf::from(
        env::args_os().nth(2)
            .ok_or_else(|| io::Error::other("Missing path"))?
    );

    let resume = env::args().nth(3).as_deref() == Some("--resume");
    let start = Instant::now();
    let resources_before_open = process_resources();
    let mut log = if resume { ReferenceLog::open(&path, 64 * 1024 * 1024)? } else { ReferenceLog::create(&path)? };
    println!("Store initialization: {:?}", start.elapsed());
    println!("Resources before opening: {resources_before_open:#?}");
    println!("Resources after opening: {:#?}", process_resources());
    println!("Index after opening: {:?}", log.index_statistics());
    println!("Next identity: {}", log.next_identity()?);

    let requested = env::args().nth(4).unwrap_or_else(|| "all_hour".to_string());
    let resumed_feeds = [requested.as_str()];
    let feeds: &[&str] = if resume || env::args().nth(4).is_some() { &resumed_feeds } else { &["all_week", "all_day", "all_hour", "all_hour", "all_hour"] };
    for (index, &feed) in feeds.iter().enumerate() {
        if index > 2 { std::thread::sleep(std::time::Duration::from_secs(60)); }
        let url = if feed.starts_with("https://") {
            feed.to_string()
        } else {
            format!(
                "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/{feed}.geojson"
            )
        };

        let start = Instant::now();
        let received = super::source::receive(&url)?;
        let acquisition = start.elapsed();

        let start = Instant::now();
        let parts = super::features(&received.information)?;
        let extraction = start.elapsed();

        let before = fs::metadata(&path)?.len();
        let resources_before_admission = process_resources();

        let start = Instant::now();
        let accepted = accept_bytes(&received.information);
        let acceptance = start.elapsed();

        let start = Instant::now();
        let (identity, count, repeated) = admit_authorized(
            accepted, &received.provenance, &parts, &mut log,
        )?;
        let admission = start.elapsed();
        println!("Resources before Admission: {resources_before_admission:#?}");
        println!("Resources after Admission: {:#?}", process_resources());
        println!("Index after Admission: {:?}", log.index_statistics());

        let after = fs::metadata(&path)?.len();

        println!("\n=== {feed} ===");
        println!("Identity: {identity}");
        println!("Observations: {}", parts.len());
        println!("Original information: {}", received.information.len());
        println!("Provenance: {}", received.provenance.len());
        println!("Referenced observations: {count}");
        println!("Referenced bytes: {repeated}");
        println!("Persisted bytes added: {}", after - before);
        println!("Acquisition: {acquisition:?}");
        println!("Extraction: {extraction:?}");
        println!("Acceptance: {acceptance:?}");
        println!("Admission: {admission:?}");

        let start = Instant::now();

        let (provenance, information) = log
            .read_indexed(identity, 64 * 1024 * 1024)?
            .ok_or_else(|| io::Error::other("Missing Emission"))?;

        assert_eq!(provenance, received.provenance);
        assert_eq!(information, received.information);

        println!("Recovery: {:?}", start.elapsed());
        println!("Resources after Recovery: {:#?}", process_resources());
        println!("Exact reconstruction: PASS");
    }

    let total = log.next_identity()? - 1;
    drop(log);

    println!("Total persisted Emissions: {total}");
    println!("Total persisted bytes: {}", fs::metadata(&path)?.len());

    Ok(())
}

pub fn retrieve() -> io::Result<()> {
    if env::args().nth(3).as_deref() == Some("--checkpoint") {
        return verify_checkpoint();
    }

    if env::args().nth(3).as_deref() == Some("--checkpoint") {
        return verify_checkpoint();
    }

    if env::args().nth(3).as_deref() == Some("--recover") {
        let source = PathBuf::from(
            env::args_os().nth(2)
                .ok_or_else(|| io::Error::other("Missing source"))?
        );

        let destination = PathBuf::from(
            env::args_os().nth(4)
                .ok_or_else(|| io::Error::other("Missing destination"))?
        );

        let report =
            outflo::persistence::referenced::recover_incomplete_tail(
                &source, &destination, 64 * 1024 * 1024,
            )?;

        println!("{report:#?}");
        return Ok(());
    }

    if std::env::args().nth(3).as_deref() == Some("--indexed") {
        return verify_indexed();
    }

    use outflo::persistence::referenced::read_emission;

    let path = PathBuf::from(
        env::args_os().nth(2)
            .ok_or_else(|| io::Error::other("Missing path"))?
    );

    let identity: u64 = env::args().nth(3)
        .ok_or_else(|| io::Error::other("Missing identity"))?
        .parse().map_err(io::Error::other)?;

    let start = Instant::now();

    let (provenance, information) =
        read_emission(&path, identity, 64 * 1024 * 1024)?
            .ok_or_else(|| io::Error::other("Emission not found"))?;

    let elapsed = start.elapsed();

    println!("=== INDIVIDUAL RETRIEVAL ===");
    println!("Identity: {identity}");
    println!("Provenance bytes: {}", provenance.len());
    println!("Information bytes: {}", information.len());
    println!("Retrieval: {elapsed:?}");
    println!("{}", String::from_utf8_lossy(&provenance));
    if env::args().nth(4).as_deref() == Some("--verify") {
        return verify_indexed();
    }

    Ok(())
}

fn verify_indexed() -> std::io::Result<()> {
    use std::time::{Instant, Duration};

    let path = std::path::PathBuf::from(
        std::env::args_os().nth(2).unwrap()
    );

    let limit = 64 * 1024 * 1024;

    let start = Instant::now();
    let mut log = ReferenceLog::open(&path, limit)?;
    let opening = start.elapsed();

    println!("Index construction: {opening:?}");
    println!("Resources: {:#?}", process_resources());

    let mut sequential = Duration::ZERO;
    let mut indexed = Duration::ZERO;

    for id in 1..log.next_identity()? {
        let start = Instant::now();
        let a = log.read_sequential(id, limit)?;
        let elapsed_a = start.elapsed();

        let start = Instant::now();
        let b = log.read_indexed(id, limit)?;
        let elapsed_b = start.elapsed();

        assert!(a.is_some());
        assert_eq!(a, b);

        sequential += elapsed_a;
        indexed += elapsed_b;

        println!(
            "Emission {id}: sequential {elapsed_a:?} \
             | indexed {elapsed_b:?} | PASS"
        );
    }

    println!("Sequential total: {sequential:?}");
    println!("Indexed total: {indexed:?}");
    println!("Indexed including opening: {:?}", opening + indexed);
    println!("Exact indexed retrieval: PASS");

    Ok(())
}

fn verify_checkpoint() -> io::Result<()> {
    let path = PathBuf::from(
        env::args_os().nth(2)
            .ok_or_else(|| io::Error::other("Missing source"))?
    );

    let checkpoint = PathBuf::from(
        env::args_os().nth(4)
            .ok_or_else(|| io::Error::other("Missing checkpoint"))?
    );

    let limit = 64 * 1024 * 1024;

    let start = Instant::now();
    let mut log = ReferenceLog::open(&path, limit)?;
    println!("Reconstructed opening: {:?}", start.elapsed());
    println!("Resources: {:#?}", process_resources());

    let start = Instant::now();
    log.checkpoint_index(&checkpoint, limit)?;
    println!("Checkpoint creation: {:?}", start.elapsed());

    drop(log);

    let start = Instant::now();
    let (mut log, reused) = ReferenceLog::open_with_index(
        &path, &checkpoint, limit, limit,
    )?;

    println!("Checkpoint opening: {:?}", start.elapsed());
    println!("Checkpoint reused: {reused}");
    println!("Resources: {:#?}", process_resources());

    assert!(reused);

    for id in 1..log.next_identity()? {
        let a = log.read_sequential(id, limit)?;
        let b = log.read_indexed(id, limit)?;

        assert!(a.is_some());
        assert_eq!(a, b);

        println!("Emission {id}: PASS");
    }

    println!("Canonical bytes: {}", fs::metadata(&path)?.len());
    println!("Index bytes: {}", fs::metadata(&checkpoint)?.len());
    println!("Exact checkpoint retrieval: PASS");

    Ok(())
}
