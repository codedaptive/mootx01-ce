// codechi:test zit
//! A start during a held reap is refused (S-196 gates G1 to G5, and the fault gates).
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use uuid::Uuid;
use crate::{now_millis, ModelRuntimeBackend, RuntimeFailure, StructuredGenerationRequest};
use super::test_support::*;
use super::super::*;

/// How long the first look of a held kill phase takes in the deadline-origin
/// gate. The SIGKILL goes out only when that look ends, so a reap deadline armed
/// before the look would expire this long before a full `REAP_DEADLINE` after the
/// kill.
const SLOW_FIRST_LOOK: Duration = Duration::from_millis(150);

/// S-196 gate G1, the deadline's origin. The reap deadline starts at the kill:
/// the SIGKILL goes out when the kill phase's first look ends, and the refusal
/// of a start arrives at least `REAP_DEADLINE` after that instant, naming the old
/// child's pid with `REAP_DEADLINE` as `waited_seconds`. The kill instant is
/// stamped in the reap hold, whose first call (the first kill-phase look) takes
/// `SLOW_FIRST_LOOK`, so the gate needs no timing window: a deadline armed before
/// that look expires `SLOW_FIRST_LOOK` early and the lower bound fails. `fallback`
/// runs the same stop on a refused stop-thread spawn.
fn refusal_arrives_a_full_reap_deadline_after_the_kill(fallback: bool) {
    let stop = HeldStop::new();
    stop.mootai.lock().fail_stop_spawn = fallback;
    let mut owner = stop.load_p();
    let old_pid = stop.pid(1);
    let killed_at: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
    let stamp = killed_at.clone();
    let engaged = stop.engaged.clone();
    stop.mootai.set_reap_hold(Arc::new(move || {
        let mut at = stamp.lock().unwrap();
        if at.is_none() {
            std::thread::sleep(SLOW_FIRST_LOOK);
            *at = Some(Instant::now());
        }
        engaged.load(Ordering::Acquire)
    }));
    let began = Instant::now();
    owner.unload();
    let started = start_q(&stop);
    let answer = started.recv_timeout((began + REFUSAL_WITHIN).saturating_duration_since(Instant::now()));
    let refused_at = Instant::now();
    let killed = *killed_at.lock().unwrap();
    let fresh_at = Instant::now();
    // A start that finds the stop already overdue fails at once. The 500 ms bound
    // is not a narrow timing window: a start that waited would wait for the
    // reap, which this gate holds until `stop.release()` below, so a refusal
    // within the bound while the hold remains shows the start was refused
    // promptly instead of waiting for the reap. It does not prove zero delay.
    let fresh = start_q(&stop).recv_timeout(Duration::from_millis(500));
    let fresh_took = fresh_at.elapsed();
    stop.release();
    let refused = Ok(Err(MootAIFailure::PreviousChildNotExited {
        process_id: old_pid, waited_seconds: REAP_DEADLINE.as_secs_f64() }));
    let case = format!("fallback={fallback}");
    assert_eq!(answer, refused, "the start was not refused with the previous child's pid ({case})");
    let killed = killed.expect("the kill phase's first look never ran");
    let after_kill = refused_at.saturating_duration_since(killed);
    assert!(after_kill >= REAP_DEADLINE,
        "the refusal came {after_kill:?} after the kill, before the reap deadline {REAP_DEADLINE:?} ({case})");
    assert!(refused_at - began < REFUSAL_WITHIN, "the first start exceeded its stop-to-refusal budget ({case})");
    assert_eq!(fresh, refused, "a fresh overdue start was not refused immediately ({case})");
    assert!(fresh_took < Duration::from_millis(500), "a fresh overdue start waited: {fresh_took:?} ({case})");
}

/// S-196 gate G1, stop thread.
#[test]
fn a_start_during_a_held_reap_is_refused_with_the_previous_childs_pid() {
    refusal_arrives_a_full_reap_deadline_after_the_kill(false);
}

/// S-196 gate G1, refused stop-thread spawn (the retained fallback stop).
#[test]
fn a_start_during_a_held_fallback_reap_is_refused_a_full_deadline_after_the_kill() {
    refusal_arrives_a_full_reap_deadline_after_the_kill(true);
}

/// S-196 gate G2. The start refused during a held reap launches no child: the
/// launch count stays at the first child's one.
#[test]
fn a_refused_start_launches_no_child() {
    let stop = HeldStop::new();
    let mut owner = stop.load_p();
    let answer = stop_then_start_q(&stop, &mut owner);
    let launches = stop.mootai.child_launches();
    stop.release();
    assert!(matches!(answer, Ok(Err(MootAIFailure::PreviousChildNotExited { .. }))),
        "the start was not refused with the previous child's pid: {answer:?}");
    assert_eq!(launches, 1, "the refused start launched a child");
}

/// S-196 gate G4. While the reap is held after the refusal, the pending count
/// stays raised, and a memory sample returns at once with no bytes: the child
/// has been killed, and the count and the sample both stay as they are until the
/// reap ends.
#[test]
fn a_held_reap_keeps_the_stop_pending_and_hides_the_child() {
    let stop = HeldStop::new();
    let mut owner = stop.load_p();
    let answer = stop_then_start_q(&stop, &mut owner);
    let pending = stop.mootai.stops_pending();
    stop.mootai.add_memory_owner("p");
    let eligible = stop.mootai.read(|st| st.memory_owners.first().map(String::as_str) == Some("p"));
    let sampled_at = Instant::now();
    let sample = stop.mootai.resident_bytes("p");
    let sample_took = sampled_at.elapsed();
    stop.release();
    assert!(matches!(answer, Ok(Err(MootAIFailure::PreviousChildNotExited { .. }))),
        "the start was not refused, so the reap was not observed past its deadline: {answer:?}");
    assert_eq!(pending, 1, "the pending count fell while the reap was held");
    assert!(eligible, "the sample must exercise an eligible first memory owner");
    assert_eq!(sample, None, "a memory sample during the held reap read {sample:?}");
    assert!(sample_took < Duration::from_millis(500), "a memory sample during the held reap took {sample_took:?}");
}

/// S-196 gate G5. Once the hold is released, the pending count clears within a
/// short wait, and the next start launches exactly one child.
#[test]
fn a_released_reap_clears_the_pending_stop_and_the_next_start_launches_one_child() {
    let stop = HeldStop::new();
    let mut owner = stop.load_p();
    let refused = stop_then_start_q(&stop, &mut owner);
    // The refusal is checked while the reap is still held; a failure here drops the hold on unwind.
    assert!(matches!(refused, Ok(Err(MootAIFailure::PreviousChildNotExited { .. }))),
        "the start was not refused while the reap was held: {refused:?}");
    let launches_before = stop.mootai.child_launches();
    stop.release();
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    let started = start_q(&stop).recv_timeout(SETTLE);
    let launches_after = stop.mootai.child_launches();
    assert!(cleared, "the pending stop did not clear within {SETTLE:?} of the release");
    assert_eq!(started, Ok(Ok("q".to_string())), "the start after the release did not succeed");
    assert_eq!(launches_after, launches_before + 1, "the start after the release did not launch exactly one child");
}

/// S-196 runtime mapping through all three shipping backend entries, with a
/// real previous child held past its reap deadline rather than a constructed error.
#[test]
fn s196_mapping_runtime_entries_report_the_live_refusal_as_unavailable() {
    let stop = HeldStop::new();
    let mut owner = stop.load_p();
    // A hosting change restarts the child at the next request: that stop is the one held past its deadline.
    stop.mootai.host(|hosting| hosting.worker_arguments = Some(vec!["--model".into()]));
    let answer = stop.task(move |child, cancelled| {
        let classified = owner.classify(&request(), &cancelled);
        let generation = StructuredGenerationRequest { request_id: Uuid::new_v4(), rendered_input: b"text".to_vec(),
            maximum_output_tokens: 4, deadline_millis: now_millis() + 1_000 };
        let generated = owner.generate(&generation, &cancelled);
        let loaded = child.backend(&descriptor("q"), None).map(|_| ()).map_err(|failure| failure.runtime_failure());
        (classified, generated, loaded)
    }).recv_timeout(SETTLE);
    let pending = stop.mootai.stops_pending();
    let launches = stop.mootai.child_launches();
    stop.release();
    let (classified, generated, loaded) = answer.expect("the runtime entries waited on the held reap");
    assert_eq!(classified, Err(RuntimeFailure::UnavailableBackend));
    assert_eq!(generated.map(|_| ()), Err(RuntimeFailure::UnavailableBackend));
    assert_eq!(loaded, Err(RuntimeFailure::UnavailableBackend));
    assert_eq!((pending, launches), (1, 1), "mapping must not reap or launch a replacement");
}

/// A denied stop-thread spawn must preserve the bounded wait/refusal lifecycle
/// for both an intentional stop and a watchdog kill, without holding the state.
#[test]
fn s196_fault_a_failed_stop_thread_spawn_keeps_lifecycle_kills_pending() {
    for graceful in [true, false] {
        let stop = HeldStop::for_stop(graceful);
        stop.mootai.lock().fail_stop_spawn = true;
        // Loaded first in both cases: the watchdog arm's owner stays alive to the end of the case.
        let mut owner = stop.load_p();
        let stopped = if graceful {
            stop.task(move |_, _| { owner.unload(); Ok(()) })
        } else {
            watchdog_request(&stop, Duration::from_millis(100))
        }.recv_timeout(SETTLE);
        let refused = start_q(&stop).recv_timeout(SETTLE);
        let pending = stop.mootai.stops_pending();
        let launches = stop.mootai.child_launches();
        let old_pid = stop.pid(1);
        stop.release();
        // The test reads the state directly, not through `lock` (which would poll
        // the fallback stop itself), so only the already-live idle watcher can
        // advance and complete the fallback stop while there are no new starts.
        // The watcher looks at most 1 s apart (MODELRUNTIMEKIT_SPEC, fallback
        // stops: "the idle watcher looks at most 1 s apart"), and `SETTLE` covers
        // that look.
        let cleared = within(SETTLE, || stop.mootai.shared.state.lock().unwrap().stops_pending == 0);
        assert!(stopped.is_ok(), "the stop blocked its caller (graceful={graceful}): {stopped:?}");
        assert_eq!(refused, Ok(Err(MootAIFailure::PreviousChildNotExited {
            process_id: old_pid, waited_seconds: REAP_DEADLINE.as_secs_f64() })),
            "a refused stop-thread spawn bypassed the held reap (graceful={graceful})");
        assert_eq!((pending, launches), (1, 1));
        assert!(cleared, "fallback did not reap after release");
        assert_eq!(start_q(&stop).recv_timeout(SETTLE), Ok(Ok("q".into())));
    }
}

/// An OS poll error is not proof of exit. Retain ownership and the refusal
/// until a successful reap poll, rather than treating every Err as a dead child.
#[test]
fn s196_fault_a_reap_poll_error_keeps_the_previous_child_pending() {
    let stop = HeldStop::new();
    let engaged = stop.engaged.clone();
    stop.mootai.lock().reap_error = Some(Arc::new(move || engaged.load(Ordering::Acquire).then_some(libc::EIO)));
    let mut owner = stop.load_p();
    let old_pid = stop.pid(1);
    let refused = stop_then_start_q(&stop, &mut owner);
    let pending = stop.mootai.stops_pending();
    let launches = stop.mootai.child_launches();
    stop.release();
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    assert_eq!(refused, Ok(Err(MootAIFailure::PreviousChildNotExited {
        process_id: old_pid, waited_seconds: REAP_DEADLINE.as_secs_f64() })),
        "an OS poll error was mistaken for a completed reap");
    assert_eq!((pending, launches), (1, 1));
    assert!(cleared, "a successful reap after the polling error did not clear the stop");
}
