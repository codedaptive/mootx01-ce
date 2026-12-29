//! Integration tests (decision 281) for the `ResidentArrayStore` sidecar temp:
//! each writes real files in a scratch directory and, where a dead writer is
//! needed, runs a real child process. The pure keep/delete decision
//! (`should_discard_temp`) and the temp-name shape are unit-tested in
//! src/engine/resident_store/tests/temp_files.rs.
//!
//! Swift twins: Tests/Integration/SynapseKitIntegrationTests/
//! SidecarTempIntegrationTests.swift, same names in camelCase.

use std::fs;
use std::path::{Path, PathBuf};
use synapsekit::{ResidentArrayStore, VectorRecordKey};

/// The pid of a child process that has run and been reaped, so the liveness
/// probe finds no process with it.
fn dead_pid() -> u32 {
    let mut child = std::process::Command::new("true").spawn().expect("spawn true");
    let pid = child.id();
    child.wait().expect("reap true");
    pid
}

/// A temp name in the per-write shape for `pid`, beside `sidecar`.
fn temp_name(sidecar: &Path, pid: u32) -> PathBuf {
    let mut name = sidecar.file_name().unwrap().to_os_string();
    name.push(format!(".{pid}.0123456789abcdef0123456789abcdef.1.tmp"));
    sidecar.with_file_name(name)
}

/// Bytes of a one-record sidecar holding `item_id`, written by a store at its
/// own path so the bytes are a whole, valid sidecar.
fn sidecar_bytes(item_id: &str, dir: &Path) -> Vec<u8> {
    let path = dir.join(format!("source-{item_id}.vec"));
    let mut store = ResidentArrayStore::new_binary(&path);
    store
        .append(VectorRecordKey::new(item_id, 0, "model-a", "1"), vec![0x5A; 32])
        .expect("append writes the sidecar");
    fs::read(&path).expect("read the written sidecar")
}

fn item_ids(path: &Path) -> Vec<String> {
    let (array, _) = ResidentArrayStore::read_sidecar(path).expect("read sidecar");
    array.keys.iter().map(|k| k.item_id.clone()).collect()
}

/// A read removes the legacy fixed-name temp and a dead writer's temp; it keeps
/// this process's own temp, a live writer's temp and the sidecar.
#[test]
fn read_discards_temp_of_unfinished_write() {
    let scratch = tempfile::Builder::new().prefix("synapsekit-sidecar-temp-").tempdir().unwrap();
    let sidecar = scratch.path().join("estate.vectors.vec");
    fs::write(&sidecar, b"not a sidecar").unwrap();

    let legacy = scratch.path().join("estate.vectors.vec.tmp");
    let dead = temp_name(&sidecar, dead_pid());
    let own = ResidentArrayStore::sidecar_temp_path(&sidecar);
    // pid 1 always runs; a non-root probe answers EPERM, which counts as alive.
    let live = temp_name(&sidecar, 1);
    for temp in [&legacy, &dead, &own, &live] {
        fs::write(temp, b"half written").unwrap();
    }

    let _ = ResidentArrayStore::read_sidecar(&sidecar);

    assert!(!legacy.exists(), "legacy fixed-name temp discarded");
    assert!(!dead.exists(), "a dead writer's temp discarded");
    assert!(own.exists(), "this process's own temp kept");
    assert!(live.exists(), "a live writer's temp kept");
    assert!(sidecar.exists(), "the sidecar itself is untouched");
}

/// Two writers of one sidecar each hold their own temp; a read between their
/// writes and their renames leaves both temps, both renames succeed, and the
/// sidecar ends as the second writer's array.
#[test]
fn interleaved_writers_both_rename_and_the_second_wins() {
    let scratch = tempfile::Builder::new().prefix("synapsekit-sidecar-temp-").tempdir().unwrap();
    let sidecar = scratch.path().join("estate.vectors.vec");
    fs::write(&sidecar, sidecar_bytes("item-zero", scratch.path())).unwrap();
    let first = sidecar_bytes("item-first", scratch.path());
    let second = sidecar_bytes("item-second", scratch.path());

    // Each writer's steps, as write_sidecar runs them: write a fresh temp, then rename it.
    let first_temp = ResidentArrayStore::sidecar_temp_path(&sidecar);
    let second_temp = ResidentArrayStore::sidecar_temp_path(&sidecar);
    assert_ne!(first_temp, second_temp);
    fs::write(&first_temp, &first).unwrap();
    fs::write(&second_temp, &second).unwrap();

    assert_eq!(item_ids(&sidecar), vec!["item-zero".to_string()]);
    assert!(first_temp.exists(), "the read keeps the first writer's temp");
    assert!(second_temp.exists(), "the read keeps the second writer's temp");

    fs::rename(&first_temp, &sidecar).expect("the first writer's rename succeeds");
    fs::rename(&second_temp, &sidecar).expect("the second writer's rename succeeds");

    assert_eq!(item_ids(&sidecar), vec!["item-second".to_string()]);
}

/// A load with no sidecar on disk still removes the legacy temp and a dead
/// writer's temp, keeps a live writer's temp, and starts empty.
#[test]
fn load_with_no_sidecar_discards_stale_temps() {
    let scratch = tempfile::Builder::new().prefix("synapsekit-sidecar-temp-").tempdir().unwrap();
    let sidecar = scratch.path().join("estate.vectors.vec");
    let legacy = scratch.path().join("estate.vectors.vec.tmp");
    let dead = temp_name(&sidecar, dead_pid());
    let live = temp_name(&sidecar, 1);
    for temp in [&legacy, &dead, &live] {
        fs::write(temp, b"half written").unwrap();
    }

    let mut store = ResidentArrayStore::new_binary(&sidecar);
    store.load().expect("a load with no sidecar succeeds");

    assert!(!legacy.exists(), "legacy fixed-name temp discarded");
    assert!(!dead.exists(), "a dead writer's temp discarded");
    assert!(live.exists(), "a live writer's temp kept");
    assert!(!sidecar.exists(), "no sidecar is created");
    assert_eq!(store.snapshot().count, 0);
}
