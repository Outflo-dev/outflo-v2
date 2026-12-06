use outflo::acceptance::accept_bytes;
use outflo::admission::admit_authorized;
use outflo::diagnostics::{
    observe_admission,
    process_resources,
};
use outflo::persistence::referenced::ReferenceLog;

use std::fs;
use std::path::Path;
use std::time::Instant;

const COUNT: usize = 16;

fn execute(path: &Path, enabled: bool) -> Vec<u8> {
    let mut store = ReferenceLog::create(path).unwrap();
    let mut last_report = None;

    let before = process_resources();
    let start = Instant::now();

    for index in 0..COUNT {
        let information = [0x00, 0xFF, index as u8];
        let provenance = b"earth";

        let identity = if enabled {
            let (result, report) = observe_admission(
                &information,
                provenance,
                &mut store,
            );

            assert_eq!(report.information_bytes, 3);
            assert_eq!(report.provenance_bytes, 5);
            assert_eq!(report.logical_bytes_added(), Some(37));

            last_report = Some(report);

            result.unwrap()
        } else {
            admit_authorized(
                accept_bytes(&information),
                provenance,
                &[],
                &mut store,
            ).unwrap().0
        };

        assert_eq!(identity, index as u64 + 1);
    }

    let elapsed = start.elapsed();
    let after = process_resources();

    println!("\nDiagnostics enabled: {}", enabled);
    println!("Emissions: {}", COUNT);
    println!("Elapsed: {:?}", elapsed);

    let cpu = after.cpu_time.and_then(|end| {
        before.cpu_time.and_then(|begin| {
            end.checked_sub(begin)
        })
    });

    println!("Process CPU expenditure: {:?}", cpu);
    println!("Resources before: {:?}", before);
    println!("Resources after: {:?}", after);

    if let Some(report) = last_report {
        println!("\n=== INDIVIDUAL ADMISSION DIAGNOSTICS ===");
        println!("{:#?}", report);
        println!("Logical bytes added: {:?}",
            report.logical_bytes_added());
        println!("CPU elapsed: {:?}", report.cpu_elapsed());
    }

    drop(store);

    fs::read(path).unwrap()
}

#[test]
fn diagnostics_preserves_canonical_bytes() {
    let directory = std::env::temp_dir().join(
        format!("outflo-diagnostics-{}", std::process::id())
    );

    fs::create_dir(&directory).unwrap();

    let ordinary = execute(
        &directory.join("ordinary.bin"),
        false,
    );

    let observed = execute(
        &directory.join("observed.bin"),
        true,
    );

    assert_eq!(ordinary, observed);
    assert_eq!(observed.len(), 4 + COUNT * 37);

    println!("\n=== DIAGNOSTIC VERIFICATION ===");
    println!("Canonical bytes: {}", observed.len());
    println!("Identical persistence: PASS");

    fs::remove_dir_all(directory).unwrap();
}
