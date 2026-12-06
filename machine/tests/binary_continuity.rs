use outflo::acceptance::accept_bytes;
use outflo::admission::admit_authorized;
use outflo::persistence::referenced::ReferenceLog;

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

fn test_directory(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(
        format!("outflo-{}-{}", name, std::process::id())
    );

    fs::create_dir(&path).unwrap();
    path
}

#[test]
fn reopens_retrieves_and_continues() {
    let directory = test_directory("continuity");
    let path = directory.join("emissions.bin");

    let mut store = ReferenceLog::create(&path).unwrap();

    let fixtures: &[(&[u8], &[u8])] = &[
        (b"earth", &[0x00, 0xFF, 0x80]),
        (b"machine", &[0xAA, 0x55]),
        (b"inference", &[0x10, 0x20, 0x30]),
    ];

    for (index, &(provenance, information)) in
        fixtures.iter().enumerate()
    {
        let id = admit_authorized(
            accept_bytes(information),
            provenance,
            &[],
            &mut store,
        ).unwrap().0;

        assert_eq!(id, index as u64 + 1);
    }

    drop(store);

    let original = fs::read(&path).unwrap();

    let mut store = ReferenceLog::open(&path, 1024).unwrap();

    for (index, &(provenance, information)) in
        fixtures.iter().enumerate()
    {
        let recovered = store.read_indexed(
            index as u64 + 1,
            1024,
        ).unwrap().unwrap();

        assert_eq!(recovered.0, provenance);
        assert_eq!(recovered.1, information);
    }

    assert!(store.read_indexed(999, 1024)
        .unwrap().is_none());

    assert!(store.read_indexed(1, 1).is_err());

    // Move cursor into the first record before appending.
    store.read_indexed(1, 1024).unwrap();

    let fourth = admit_authorized(
        accept_bytes(&[0xDE, 0xAD, 0xBE, 0xEF]),
        b"earth",
        &[],
        &mut store,
    ).unwrap().0;

    assert_eq!(fourth, 4);

    drop(store);

    let final_bytes = fs::read(&path).unwrap();

    assert_eq!(
        &final_bytes[..original.len()],
        original.as_slice()
    );

    assert_eq!(
        final_bytes.len() - original.len(),
        38
    );

    let mut store = ReferenceLog::open(&path, 1024).unwrap();

    let recovered = store.read_indexed(4, 1024)
        .unwrap().unwrap();

    assert_eq!(recovered.0, b"earth");
    assert_eq!(recovered.1, [0xDE, 0xAD, 0xBE, 0xEF]);

    drop(store);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn refuses_incomplete_records_without_modification() {
    let directory = test_directory("incomplete");

    for length in [8usize, 18usize] {
        let path = directory.join(format!("tail-{length}.bin"));

        let mut store =
            ReferenceLog::create(&path).unwrap();

        admit_authorized(
            accept_bytes(&[0x00, 0xFF]),
            b"earth",
            &[],
            &mut store,
        ).unwrap().0;

        drop(store);

        let prefix = fs::read(&path).unwrap();

        let mut store = ReferenceLog::open(&path, 1024).unwrap();

        admit_authorized(
            accept_bytes(&[1, 2, 3, 4]),
            b"earth",
            &[],
            &mut store,
        ).unwrap();

        drop(store);

        let complete = fs::read(&path).unwrap();

        fs::write(
            &path,
            &complete[..prefix.len() + length],
        ).unwrap();

        let before = fs::read(&path).unwrap();

        let result = ReferenceLog::open(&path, 1024);

        assert!(matches!(
            result,
            Err(ref error)
                if error.kind() == ErrorKind::UnexpectedEof
        ));

        assert_eq!(fs::read(&path).unwrap(), before);
    }

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn refuses_invalid_identity_sequence() {
    let directory = test_directory("invalid-identity");
    let path = directory.join("emissions.bin");

    let mut store = ReferenceLog::create(&path).unwrap();

    admit_authorized(
        accept_bytes(&[1, 2, 3]),
        b"earth",
        &[],
        &mut store,
    ).unwrap();

    drop(store);

    let mut bytes = fs::read(&path).unwrap();
    bytes[4..12].copy_from_slice(&7u64.to_le_bytes());

    fs::write(&path, &bytes).unwrap();

    let result = ReferenceLog::open(&path, 1024);

    assert!(matches!(
        result,
        Err(ref error)
            if error.kind() == ErrorKind::InvalidData
    ));

    assert_eq!(fs::read(&path).unwrap(), bytes);

    fs::remove_dir_all(directory).unwrap();
}
