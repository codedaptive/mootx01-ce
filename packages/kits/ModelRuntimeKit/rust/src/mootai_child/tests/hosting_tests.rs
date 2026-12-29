// codechi:test zit
//! Health, the idle exit, the hosting's start options, and protocol faults.
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::time::{Duration, Instant};
use crate::protocol::{WorkerResponse, PROTOCOL_VERSION};
use crate::{ChipSlotCount, ModelComputeUnit, ModelLoadState, ModelLoadStatus, RuntimeFailure};
use super::test_support::*;
use super::super::*;

/// Health reports the child's resident bytes through its public response.
/// Retries cover transient watcher contention without an idle-exit race.
#[test]
fn health_reports_the_childs_resident_bytes() {
    const ATTEMPTS: u64 = 20;
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack.bin");
    let mut script = String::from(r#"next; /bin/cat "$0/ack.bin"; "#);
    // The load uses id 1; every health retry has its own matching response.
    // One spare response keeps the retry cap below the scripted answer count.
    for id in 2..=(ATTEMPTS + 2) {
        let name = format!("health-{id}.bin");
        frames(&[WorkerResponse::empty(id)], root, &name);
        script.push_str(&format!(r#"next; /bin/cat "$0/{name}"; "#));
    }
    script.push_str("exec /bin/cat > /dev/null");
    let mootai = child(&script, root);
    let _backend = mootai.backend(&descriptor("p"), None).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut reported = false;
    // A missed try_lock is transient; retries stop at two seconds or 20 calls,
    // so they never exhaust the fixture and wait for health's 30-second timeout.
    for _ in 0..ATTEMPTS {
        if Instant::now() >= deadline { break; }
        if mootai.health().is_some_and(|h| h.resident_bytes.is_some()) {
            reported = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(reported, "health does not report the child's resident bytes within the retry budget");
}

/// The idle exit: with nothing in flight for `idle`, the child exits and
/// nothing answers `health` until a request starts a new one.
#[test]
fn an_idle_child_exits_and_health_then_reports_no_child() {
    let dir = scratch();
    let root = dir.path();
    let mut health = WorkerResponse::empty(2);
    health.slots = Some(ChipSlotCount { neural_engine: 2, gpu: 2, cpu: 2 });
    health.load_state = Some(vec![ModelLoadStatus { model: "p".into(), state: ModelLoadState::Running,
        unit: Some(ModelComputeUnit::NeuralEngine), reason: None }]);
    frames(&[ack(1, "p")], root, "ack.bin");
    frames(&[health], root, "health.bin");
    let mootai = child_with(r#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/health.bin"; exec /bin/cat > /dev/null"#, root,
        MootAIChildLimits::new(1, 0), None, None);
    let _backend = mootai.backend(&descriptor("p"), None).unwrap();
    let reported = mootai.health().unwrap();
    assert_eq!(reported.slots, Some(ChipSlotCount { neural_engine: 2, gpu: 2, cpu: 2 }));
    assert_eq!(reported.load_states, [ModelLoadStatus { model: "p".into(), state: ModelLoadState::Running,
        unit: Some(ModelComputeUnit::NeuralEngine), reason: None }]);
    assert!(eventually(|| !mootai.is_running()));
    assert_eq!(mootai.health(), None);
    assert_eq!(mootai.child_launches(), 1);
}

/// A change of hosting restarts a running child between requests, with the
/// new start options.
#[test]
fn a_hosting_change_restarts_the_child_with_the_new_arguments() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack1.bin");
    frames(&[ack(2, "q")], root, "ack2.bin");
    let mootai = child(r#"echo "$@" >> "$0/arguments"; if [ "$1" = "--span-encoder" ]; then next; /bin/cat "$0/ack2.bin"; exec /bin/cat > /dev/null; fi; next; /bin/cat "$0/ack1.bin"; exec /bin/cat > /dev/null"#, root);
    mootai.backend(&descriptor("p"), None).unwrap();
    mootai.host(|hosting| hosting.span_encoder = Some("/models/arctic".into()));
    mootai.backend(&descriptor("q"), None).unwrap();
    assert_eq!(mootai.child_launches(), 2);
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), "\n--span-encoder /models/arctic\n");
}

/// The hosting's start options: the encoders, the GPU-first models in order,
/// then the worker options after `--`.
#[test]
fn the_hostings_start_arguments() {
    let hosting = MootAIHosting { span_encoder: Some("/e".into()), pair_scorer: Some("/s".into()),
        worker_arguments: Some(vec!["--gguf".into(), "/a.gguf".into()]) };
    let gpu_first: BTreeSet<String> = ["nuextract".to_string(), "arctic".to_string()].into();
    assert_eq!(hosting.arguments(&gpu_first, None), ["--span-encoder", "/e", "--pair-scorer", "/s", "--gpu-first", "arctic",
        "--gpu-first", "nuextract", "--", "--gguf", "/a.gguf"].map(OsString::from));
    assert!(MootAIHosting::default().arguments(&BTreeSet::new(), None).is_empty() && MootAIHosting::default().is_empty());
    let encoder = MootAIHosting { span_encoder: Some("/e".into()), pair_scorer: None, worker_arguments: Some(vec!["x".into()]) };
    let gpu_first: BTreeSet<String> = ["b".to_string(), "a".to_string()].into();
    assert_eq!(encoder.arguments(&gpu_first, Some(ModelComputeUnit::Cpu)), ["--span-encoder", "/e", "--gpu-first", "a",
        "--gpu-first", "b", "--start-unit", "cpu", "--", "x"].map(OsString::from));
}

/// A mootai of another protocol refuses this one ("unsupported mootai protocol
/// 6"), answering under its own version or this one: a protocol fault, failed
/// at once and never resent, since a fresh copy of the same program would
/// refuse again. The child starts once.
#[test]
fn a_protocol_version_refusal_is_a_protocol_fault_and_is_not_resent() {
    for answered_version in [7, PROTOCOL_VERSION] {
        let dir = scratch();
        let root = dir.path();
        frames(&[ack(1, "p")], root, "ack.bin");
        frames(&[WorkerResponse { protocol_version: answered_version,
            ..WorkerResponse::failure(2, format!("unsupported mootai protocol {PROTOCOL_VERSION}")) }], root, "refusal.bin");
        let mootai = child(r#"echo started >> "$0/starts"; next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/refusal.bin"; exec /bin/cat > /dev/null"#, root);
        let _backend = mootai.backend(&descriptor("p"), None).unwrap();
        let failure = mootai.classify("p", &request(), &never()).unwrap_err();
        assert!(matches!(failure, MootAIFailure::MalformedResponse(_)), "{answered_version}: {failure:?}");
        assert_eq!(failure.runtime_failure(), RuntimeFailure::MalformedOutput);
        assert_eq!(mootai.child_launches(), 1, "{answered_version}");
        assert_eq!(std::fs::read_to_string(root.join("starts")).unwrap(), "started\n");
    }
}

/// A child that answers every request it reads with a frame that does not decode
/// (a length of 3, then `{x}`) has broken the protocol: the request fails with
/// `MalformedResponse` and is not resent, since a fresh copy of the same program
/// would answer the same way. The script answers every request it reads, so a
/// resend would show as a second start.
#[test]
fn a_frame_that_does_not_decode_is_a_protocol_fault_and_is_not_resent() {
    let dir = scratch();
    let root = dir.path();
    std::fs::write(root.join("garbage.bin"), [&[0u8, 0, 0, 3][..], b"{x}"].concat()).unwrap();
    let mootai = child(r#"echo started >> "$0/starts"; while next; do /bin/cat "$0/garbage.bin"; done"#, root);
    let failure = mootai.backend(&descriptor("p"), None).err().expect("an undecodable frame loaded the package");
    assert_eq!(mootai.child_launches(), 1, "{failure:?}");
    assert_eq!(std::fs::read_to_string(root.join("starts")).unwrap(), "started\n");
    assert!(matches!(failure, MootAIFailure::MalformedResponse(_)), "{failure:?}");
}

/// A child that answers every request it reads with a well-formed frame of this
/// protocol for request 999, which nothing holds in flight, has broken the
/// protocol in the same way: the request fails with `MalformedResponse` and is
/// not resent. The script answers every request it reads, so a resend would show
/// as a second start.
#[test]
fn an_answer_to_no_request_in_flight_is_a_protocol_fault_and_is_not_resent() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(999, "p")], root, "stray.bin");
    let mootai = child(r#"echo started >> "$0/starts"; while next; do /bin/cat "$0/stray.bin"; done"#, root);
    let failure = mootai.backend(&descriptor("p"), None).err().expect("an answer to no request in flight loaded the package");
    assert_eq!(mootai.child_launches(), 1, "{failure:?}");
    assert_eq!(std::fs::read_to_string(root.join("starts")).unwrap(), "started\n");
    assert!(matches!(failure, MootAIFailure::MalformedResponse(_)), "{failure:?}");
}

#[test]
fn a_request_with_no_model_and_no_running_child_is_unavailable() {
    let dir = scratch();
    let mootai = supervisor("exec /bin/cat > /dev/null", dir.path());
    let health = mootai.exchange(None, None, Duration::from_secs(1), false,
        &|id| crate::protocol::WorkerRequest { health: Some(crate::protocol::HealthRequest {}), ..crate::protocol::WorkerRequest::empty(id) },
        &never());
    assert_eq!(health.err(), Some(MootAIFailure::Unavailable("no mootai child runs".into())));
    assert_eq!((mootai.health(), mootai.child_launches()), (None, 0));
}
