// codechi:test zit
use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};
use model_runtime_kit::mootai_child::test_seams::running_process;
use model_runtime_kit::mootai_child::{MootAIChild, MootAIChildLimits};
use model_runtime_kit::protocol::{write_frame, WorkerResponse};
use model_runtime_kit::ModelPackageDescriptor;

const NEXT: &str = r#"next() { set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1); [ $# -eq 4 ] || exit 0; /bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) of=/dev/null 2>/dev/null; }; "#;

const BOUND: i64 = 20;

fn open_descriptors() -> i64 { std::fs::read_dir("/dev/fd").unwrap().count() as i64 }

fn eventually(condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if condition() { return true; }
        std::thread::sleep(Duration::from_millis(10));
    }
    condition()
}

fn write_ack(root: &Path) {
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &WorkerResponse::acknowledgement(1, "p")).unwrap();
    std::fs::write(root.join("ack1.bin"), bytes).unwrap();
}

fn descriptor() -> ModelPackageDescriptor {
    serde_json::from_str(r#"{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arctic-finder-member-v1","precision":"fp16","backendABI":"arctic-finder-member-v1","adapterVersion":"a","supportedTaskKinds":["classification"],"languages":["en"],"inputLimit":65536,"outputLimit":0,"installedBytes":2,"estimatedPeakBytes":100}"#).unwrap()
}

fn start_end_and_reap(root: &Path) {
    let script = format!(r#"{NEXT}next; /bin/cat "$0/ack1.bin"; exec /bin/sleep 30"#);
    let prefix: Vec<OsString> = vec!["-c".into(), script.into(), root.as_os_str().to_owned()];
    let mootai = MootAIChild::new("/bin/sh", prefix, MootAIChildLimits::new(0, 0), None).unwrap();
    drop(mootai.backend(&descriptor(), None).unwrap());
    let process = running_process(&mootai, "p").unwrap();
    drop(mootai);
    let mut child = process.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let _ = child.kill();
    child.wait().unwrap();
}

fn fail_launch(executable: &Path) {
    std::os::unix::fs::symlink("/bin/sh", executable).unwrap();
    let mootai = MootAIChild::new(executable, vec!["-c".into()], MootAIChildLimits::new(0, 0), None).unwrap();
    std::fs::remove_file(executable).unwrap();
    assert!(mootai.backend(&descriptor(), None).is_err());
}

#[test]
fn spawned_and_failed_launches_release_their_descriptors() {
    let dir = tempfile::tempdir().unwrap();
    write_ack(dir.path());
    let before = open_descriptors();
    for _ in 0..50 { start_end_and_reap(dir.path()); }
    let settled = eventually(|| open_descriptors() < before + BOUND);
    let after = open_descriptors();
    let delta = after - before;
    assert!(settled && delta < BOUND, "started children leaked descriptors: before={before}, after={after}, delta={delta}");

    let executable = dir.path().join("child");
    let before = open_descriptors();
    for _ in 0..50 { fail_launch(&executable); }
    let after = open_descriptors();
    let delta = after - before;
    assert!(delta < BOUND, "failed launches leaked descriptors: before={before}, after={after}, delta={delta}");
}
