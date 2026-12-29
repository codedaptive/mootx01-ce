// Kept whole past 150 lines: the shared scripted-child fixtures every test file in this folder uses.
//! The setup the mootai child tests share. Each scripted `/bin/sh` child
//! reads one request frame (`next`) before it answers it, as mootai does, so
//! an answer never precedes its request. Request ids run on across children.
//! Where a test needs a request held in the child, the script marks a file and
//! waits for the test's go-ahead file, so no test depends on a sleep's length.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use uuid::Uuid;
use crate::protocol::{write_frame, ClassifierOutput, ClassifierScore, WorkerResponse};
use crate::{now_millis, ClassificationRequest, ModelPackageDescriptor, RuntimeLabel, RuntimeScore};
use super::super::{monotonic_seconds, ChildSetup, FallbackStop, MootAIChild, MootAIModelChild, MootAIChildLimits, MootAIDeathReport, MootAIUptime,
    ReapPolicy};

mod held_stop;
pub(super) use held_stop::*;

/// Reads one frame from stdin (its 4-byte big-endian length, then its body);
/// exits quietly at end of file.
pub(super) const NEXT: &str = r#"next() { set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1); [ $# -eq 4 ] || exit 0; /bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) of=/dev/null 2>/dev/null; }; "#;

/// Marks `held` and waits for the test's `go`.
pub(super) const HOLD: &str = r#"/usr/bin/touch "$0/held"; while [ ! -e "$0/go" ]; do /bin/sleep 0.02; done; "#;

/// Waits up to ten seconds for `condition`; whether it held.
pub(super) fn eventually(condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if condition() { return true; }
        std::thread::sleep(Duration::from_millis(10));
    }
    condition()
}

/// Writes `responses` as frames to `root/name`, for a scripted child to `cat`.
pub(super) fn frames(responses: &[WorkerResponse], root: &Path, name: &str) {
    let mut bytes = Vec::new();
    for response in responses { write_frame(&mut bytes, response).unwrap(); }
    std::fs::write(root.join(name), bytes).unwrap();
}

/// A child of `/bin/sh` running `script` (after the `next` helper) with the
/// fixture directory as `$0`.
pub(super) fn child_with(script: &str, root: &Path, limits: MootAIChildLimits, uptime: Option<MootAIUptime>,
              deaths: Option<&DeathLog>) -> MootAIModelChild {
    let prefix: Vec<OsString> = vec!["-c".into(), format!("{NEXT}{script}").into(), root.as_os_str().to_owned()];
    let report = deaths.map(|log| { let log = log.clone(); Arc::new(move |d: &ModelPackageDescriptor| log.add(d)) as MootAIDeathReport });
    model_child("/bin/sh", prefix, limits, uptime, report)
}

pub(super) fn model_child(executable: &str, prefix: Vec<OsString>, limits: MootAIChildLimits, uptime: Option<MootAIUptime>,
                          report: Option<MootAIDeathReport>) -> MootAIModelChild {
    let uptime = uptime.unwrap_or_else(|| Arc::new(monotonic_seconds));
    MootAIModelChild::new("p", None, Arc::new(ChildSetup::new(executable.into(), prefix, limits, uptime, report).unwrap()))
}

pub(super) fn child(script: &str, root: &Path) -> MootAIModelChild { child_with(script, root, MootAIChildLimits::default(), None, None) }

pub(super) fn supervisor(script: &str, root: &Path) -> MootAIChild {
    let prefix: Vec<OsString> = vec!["-c".into(), format!("{NEXT}{script}").into(), root.as_os_str().to_owned()];
    MootAIChild::new("/bin/sh", prefix, MootAIChildLimits::default(), None).unwrap()
}

pub(super) fn descriptor(package_id: &str) -> ModelPackageDescriptor {
    let mut value: serde_json::Value = serde_json::from_str(r#"{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arctic-finder-member-v1","precision":"fp16","backendABI":"arctic-finder-member-v1","adapterVersion":"a","supportedTaskKinds":["classification"],"languages":["en"],"inputLimit":65536,"outputLimit":0,"installedBytes":2,"estimatedPeakBytes":100}"#).unwrap();
    value["packageID"] = serde_json::json!(package_id);
    serde_json::from_str(&value.to_string()).unwrap()
}

pub(super) fn request() -> ClassificationRequest {
    ClassificationRequest { request_id: Uuid::new_v4(), text: "Ada wrote".into(),
        labels: vec![RuntimeLabel { id: "a".into(), text: "A".into() }], multi_label: true, task_recipe: "r".into(),
        limit: 1, deadline_millis: now_millis() + 20_000 }
}

pub(super) fn classified(request_id: u64, value: f64) -> WorkerResponse {
    WorkerResponse::classification(request_id, ClassifierOutput {
        scores: vec![ClassifierScore { label_id: "a".into(), value }], covered_labels: 1, truncated: false })
}

pub(super) fn ack(request_id: u64, package_id: &str) -> WorkerResponse { WorkerResponse::acknowledgement(request_id, package_id) }

pub(super) fn scores(value: f64) -> Vec<RuntimeScore> { vec![RuntimeScore { label_id: "a".into(), value }] }

pub(super) fn never() -> AtomicBool { AtomicBool::new(false) }

/// The packages a death report was called with.
#[derive(Clone, Default)]
pub(super) struct DeathLog(Arc<Mutex<Vec<String>>>);
impl DeathLog {
    pub(super) fn add(&self, descriptor: &ModelPackageDescriptor) { self.0.lock().unwrap().push(descriptor.package_id.clone()); }
    pub(super) fn all(&self) -> Vec<String> { self.0.lock().unwrap().clone() }
}

/// Seconds on a test clock standing in for the monotonic clock.
#[derive(Clone)]
pub(super) struct TestClock(Arc<Mutex<f64>>);
impl TestClock {
    pub(super) fn new() -> Self { Self(Arc::new(Mutex::new(1_000.0))) }
    pub(super) fn uptime(&self) -> MootAIUptime { let clock = self.clone(); Arc::new(move || *clock.0.lock().unwrap()) }
    pub(super) fn advance(&self, seconds: f64) { *self.0.lock().unwrap() += seconds; }
}

pub(super) fn scratch() -> tempfile::TempDir { tempfile::tempdir().unwrap() }

/// Writes an empty file at `.0` when dropped, so a child held open for a test
/// exits on every way out of that test, a panic included.
pub(super) struct ReleaseOnDrop(pub(super) PathBuf);
impl Drop for ReleaseOnDrop {
    fn drop(&mut self) { let _ = std::fs::write(&self.0, b""); }
}

/// What `Shared`'s drop (the teardown) holds when the last clone of a child goes.
pub(super) enum Teardown {
    /// A running child (`State.child`), killed with `kill_now(.., false)`.
    Running,
    /// A retained fallback stop (`State.fallback_stop`) that has (`true`) or has
    /// not sent its SIGKILL, killed with `kill_now(.., stop.signalled)`.
    Retained { signalled: bool },
}

/// A child in `case` and a clone of the shared `Child` handle of the real
/// process it holds, with its seams set by `seams` before the child launches or
/// the stop is built (a stop copies the seams when it begins). No lifecycle call
/// takes the state afterwards: a fallback stop is polled by every `lock`, which
/// would look at it before the teardown does. The caller owns the child and owns
/// the process's reap, which it does through the handle: every thread that can
/// reap this process (the teardown, its reaper, and for a running child its
/// pipe reader and writer, whose ends poll the real `Child::try_wait`) reaps it
/// through this same handle, so a reap by any of them is cached in the handle.
pub(super) fn teardown_fixture(case: &Teardown, root: &Path, seams: impl FnOnce(&MootAIModelChild))
    -> (MootAIModelChild, Arc<Mutex<std::process::Child>>) {
    match case {
        Teardown::Running => {
            frames(&[ack(1, "p")], root, "ack1.bin");
            let mootai = child_with(HELD_CHILD, root, MootAIChildLimits::new(0, 0), None, None);
            seams(&mootai);
            // The load starts the child and returns after its answer.
            drop(mootai.backend(&descriptor("p"), None).unwrap());
            // No fallback stop exists yet, so this `read` (a `lock`) polls nothing.
            let process = mootai.read(|st| Arc::clone(&st.child.as_ref().unwrap().process));
            (mootai, process)
        }
        Teardown::Retained { signalled } => {
            let mootai = model_child("/bin/sleep", vec!["30".into()], MootAIChildLimits::new(0, 0), None, None);
            seams(&mootai);
            let process = std::process::Command::new("/bin/sleep").arg("30").spawn().unwrap();
            let pid = process.id();
            let process = Arc::new(Mutex::new(process));
            let mut st = mootai.lock();
            let mut stop = FallbackStop::new(Arc::clone(&process), pid, ReapPolicy::of(&st), None);
            stop.signalled = *signalled;
            st.fallback_stop = Some(stop);
            drop(st);
            (mootai, process)
        }
    }
}

/// End the fixture's process and leave it reaped, through its shared `Child`
/// handle, never by bare pid. Under the handle's mutex the process is either
/// unreaped, so its pid is still this process's own child (a zombie at worst)
/// and cannot have been reused, or already reaped by a thread polling through
/// this handle, which cached the exit status. `Child::kill` sends no signal
/// when a status is cached, and `Child::wait` returns the cached status, so
/// neither call can reach a reused pid. Nothing in this test binary reaps by
/// `waitpid(-1)`, the one reap that would bypass the handle (`ReapPolicy::look`).
/// Returns `Child::wait`'s result: the process's exit status, which is the cached
/// one when another thread reaped it through the handle first.
pub(super) fn end_and_reap(process: &Mutex<std::process::Child>) -> std::io::Result<std::process::ExitStatus> {
    let mut child = process.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let _ = child.kill();
    child.wait()
}
