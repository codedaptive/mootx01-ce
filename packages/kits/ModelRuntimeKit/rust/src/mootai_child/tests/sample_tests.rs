// codechi:test zit
//! Memory samples never wait (S-173), and a start waits for a graceful stop (S-191).
use std::sync::Arc;
use std::time::{Duration, Instant};
use crate::ModelRuntimeBackend;
use super::test_support::*;
use super::super::*;

/// Ruling S-173: a memory sample never waits on the mootai child's state lock.
/// Another thread holds the state while the sample is taken. The sample must
/// arrive within a second with no worker bytes, which is what it reports when
/// it finds the state held: the sample takes the state with `try_lock`.
#[test]
fn a_sample_does_not_wait_on_the_state_lock() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack.bin");
    let mootai = child(r#"next; /bin/cat "$0/ack.bin"; exec /bin/cat > /dev/null"#, root);
    let backend = mootai.backend(&descriptor("p"), None).unwrap();
    let state = mootai.shared.state.lock().unwrap();
    let (sent, received) = std::sync::mpsc::channel();
    let sampler = std::thread::spawn(move || { let _ = sent.send(backend.observed_memory(0).worker_bytes); });
    let sampled = received.recv_timeout(Duration::from_secs(1));
    // The guard goes before any assertion, so the sampler always finishes and is joined.
    drop(state);
    sampler.join().unwrap();
    assert_eq!(sampled, Ok(None), "a memory sample waited on the mootai state lock");
}

/// Ruling S-173: a memory sample never waits on the running child's lock. The
/// state is released, then another thread holds the child's process. The sample
/// must arrive within a second with no worker bytes: the sample takes the child
/// with `try_lock` as well.
#[test]
fn a_sample_does_not_wait_on_the_child_lock() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack.bin");
    let mootai = child(r#"next; /bin/cat "$0/ack.bin"; exec /bin/cat > /dev/null"#, root);
    let backend = mootai.backend(&descriptor("p"), None).unwrap();
    let process = {
        let state = mootai.shared.state.lock().unwrap();
        Arc::clone(&state.child.as_ref().unwrap().process)
    };
    let held = process.lock().unwrap();
    let (sent, received) = std::sync::mpsc::channel();
    let sampler = std::thread::spawn(move || { let _ = sent.send(backend.observed_memory(0).worker_bytes); });
    let sampled = received.recv_timeout(Duration::from_secs(1));
    // The guard goes before any assertion, so the sampler always finishes and is joined.
    drop(held);
    sampler.join().unwrap();
    assert_eq!(sampled, Ok(None), "a memory sample waited on the running child's lock");
}

/// Ruling S-173: a memory sample during a graceful stop returns promptly. The
/// child answers its load, then keeps running after its stdin ends, until the
/// test releases it. The idle exit starts the stop, which takes the child out
/// of the state before it closes stdin, so the sample arrives at once and
/// reports no worker bytes.
#[test]
fn a_sample_during_a_held_graceful_stop_returns_promptly() {
    let dir = scratch();
    let root = dir.path();
    let _release = ReleaseOnDrop(root.join("release"));
    frames(&[ack(1, "p")], root, "ack.bin");
    let mootai = child_with(r#"echo $$ > "$0/pid"; next; /bin/cat "$0/ack.bin"; /bin/cat > /dev/null; /usr/bin/touch "$0/eof"; while [ ! -e "$0/release" ]; do /bin/sleep 0.02; done"#,
        root, MootAIChildLimits::new(1, 0), None, None);
    let backend = mootai.backend(&descriptor("p"), None).unwrap();
    assert!(eventually(|| root.join("eof").exists()), "the idle exit did not close the child's stdin");
    let pid = std::fs::read_to_string(root.join("pid")).unwrap();
    let (sent, received) = std::sync::mpsc::channel();
    let sampler = std::thread::spawn(move || { let _ = sent.send(backend.observed_memory(0).worker_bytes); });
    let sampled = received.recv_timeout(Duration::from_secs(1));
    std::fs::write(root.join("release"), b"").unwrap();
    // A liveness probe by bare pid, on purpose: it sends no signal and reaps
    // nothing, and its failure (ESRCH) is the observation that the released
    // child is gone and reaped. The test holds no handle to the child.
    let gone = eventually(|| !std::process::Command::new("/bin/kill")
        .args(["-0", pid.trim()]).stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null()).status().unwrap().success());
    sampler.join().unwrap();
    assert_eq!(sampled, Ok(None), "a memory sample waited on a child in its graceful stop");
    assert!(gone, "the child released from its graceful stop was not reaped");
}

/// Ruling S-191: a start waits for the previous child's graceful stop to end, so
/// two mootai children are never resident at once. The first child holds once
/// its stdin ends until the release file appears. A hosting change restarts it,
/// and the request for `q` then starts the replacement. While the stop is held
/// that start waits: no second launch happens, the request does not complete,
/// and a memory sample reads none (S-173). Released, the stop ends, exactly one
/// more child starts, answers `q`, and samples. The Swift twin is
/// `MootAIChildStopTests.swift` `aRequestDuringAHeldStopStartsItsChildOnlyAfterTheOldChildExits`,
/// which asserts the same property.
#[test]
fn a_restart_during_a_held_graceful_stop_starts_no_child_until_the_stop_ends() {
    let dir = scratch();
    let root = dir.path();
    let _release = ReleaseOnDrop(root.join("release"));
    frames(&[ack(1, "p")], root, "ack1.bin");
    frames(&[ack(2, "q")], root, "ack2.bin");
    // The first child answers the load of `p` (request 1), then holds once its stdin ends until the release file
    // appears. It also exits once the fixture directory is gone, so a test that ends first leaves no child running
    // against a deleted directory. The replacement, started with `--span-encoder`, answers the load of `q`
    // (request 2) and runs until its stdin ends. It does not `exec` its drain: an `exec` with a stdout redirect
    // closes the pipe to the daemon, which reads the end of file as the child's death and kills the child.
    let mootai = child(r#"if [ "$1" = "--span-encoder" ]; then next; /bin/cat "$0/ack2.bin"; /bin/cat > /dev/null; exit 0; fi; next; /bin/cat "$0/ack1.bin"; /bin/cat > /dev/null; /usr/bin/touch "$0/eof"; while [ ! -e "$0/release" ] && [ -d "$0" ]; do /bin/sleep 0.02; done"#, root);
    let _owner = mootai.backend(&descriptor("p"), None).unwrap();
    mootai.host(|hosting| hosting.span_encoder = Some("/models/arctic".into()));
    // The request for `q` runs on a thread of its own: while the old child's stop is held it waits, and the test must not.
    let (sent, received) = std::sync::mpsc::channel();
    let requester = mootai.clone();
    let caller = std::thread::spawn(move || { let _ = sent.send(requester.backend(&descriptor("q"), None)); });
    // Observations only. The release comes before any assertion, and the caller is joined before any assertion.
    let stop_began = eventually(|| root.join("eof").exists());
    let waiting = eventually(|| mootai.starts_waiting_for_stop() == 1);
    let launches_during_hold = mootai.child_launches();
    let early = received.try_recv();
    let early_is_empty = matches!(early, Err(std::sync::mpsc::TryRecvError::Empty));
    let sample_started = Instant::now();
    let sample = mootai.resident_bytes("p");
    let sample_elapsed = sample_started.elapsed();
    std::fs::write(root.join("release"), b"").unwrap();
    let answered = match early {
        // A request that completed during the hold is kept, so its outcome still reaches the messages below.
        Ok(result) => Ok(result),
        Err(_) => received.recv_timeout(SETTLE),
    };
    caller.join().unwrap();
    let launches_after = mootai.child_launches();
    let resident_again = eventually(|| mootai.resident_bytes("p").is_some());
    let answer = match &answered {
        Ok(Ok(_)) => "answered".to_string(),
        Ok(Err(error)) => format!("refused with {error:?}"),
        Err(error) => format!("unanswered: {error:?}"),
    };
    assert_eq!(launches_during_hold, 1, "a restart launched a replacement child while the old child's stop was held");
    assert!(stop_began, "the restart did not close the old child's stdin");
    assert!(waiting, "the replacement's start did not wait for the pending stop");
    assert!(early_is_empty, "the request for the replacement completed while the old child's stop was held");
    assert_eq!(sample, None, "a memory sample during the held stop read {sample:?}");
    assert!(sample_elapsed < Duration::from_secs(1), "a memory sample during the held stop took {sample_elapsed:?}");
    assert!(matches!(answered, Ok(Ok(_))), "the request for the replacement did not complete once the stop ended: {answer}");
    assert_eq!(launches_after, 2, "the replacement did not start exactly once after the old child's stop ended");
    assert!(resident_again, "the replacement's memory did not sample once the old child's stop ended");
}
