// codechi:test zit
//! ECHILD, a failed launch, a stop thread that unwinds, and a busy child handle.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::ModelRuntimeBackend;
use super::test_support::*;
use super::super::*;

/// One case of the S-196 ECHILD gate: a stop (graceful, or a watchdog kill) on
/// the stop thread or, with `fallback`, on a refused stop-thread spawn, whose
/// polls fail with ECHILD. On the process's own child, ECHILD means another
/// process reaped it: the stop completes at once, with no SIGKILL, the pending
/// count falls, no start is refused, and the next start launches one child. The
/// injected error stands in for that reap, so the real child may still be
/// running and unreaped; the test ends it itself through the shared `Child`
/// handle (`end_and_reap`) after the release, whether or not the stop cleared.
/// Every reap of this child goes through that handle and caches the status, so
/// the cleanup signals nothing and waits on nothing a reap already ended.
fn echild_on_our_own_child_clears_the_stop_with_no_signal(fallback: bool, graceful: bool) {
    let stop = HeldStop::for_stop(graceful);
    let reaped_elsewhere = Arc::new(AtomicBool::new(true));
    let signals = {
        let injected = reaped_elsewhere.clone();
        let mut st = stop.mootai.lock();
        st.fail_stop_spawn = fallback;
        st.reap_error = Some(Arc::new(move || injected.load(Ordering::Acquire).then_some(libc::ECHILD)));
        st.signals_sent.clone()
    };
    // Loaded first in both cases: the watchdog arm's owner stays alive to the end of the case.
    let mut owner = stop.load_p();
    // No fallback stop exists yet, so this `read` (a `lock`) polls nothing.
    let process = stop.mootai.read(|st| Arc::clone(&st.child.as_ref().unwrap().process));
    let stopped = if graceful {
        stop.task(move |_, _| { owner.unload(); Ok(()) })
    } else {
        watchdog_request(&stop, Duration::from_millis(100))
    }.recv_timeout(SETTLE);
    // Each look goes through `lock`, which polls a fallback stop.
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    // Later polls, the second child's teardown included, read the OS again.
    reaped_elsewhere.store(false, Ordering::Release);
    let signals_at_clear = signals.load(Ordering::Acquire);
    let overdue = stop.mootai.read(|st| st.overdue_stop.is_some());
    stop.release();
    // Unconditional: a reap by the stop or the pipe reader went through this
    // handle and cached the status, which `end_and_reap` returns unsignalled.
    let _ = end_and_reap(&process);
    let started = start_q(&stop).recv_timeout(SETTLE);
    let launches = stop.mootai.child_launches();
    let signals_at_end = signals.load(Ordering::Acquire);
    let case = format!("fallback={fallback} graceful={graceful}");
    assert!(stopped.is_ok(), "the stop blocked its caller ({case}): {stopped:?}");
    assert!(cleared, "an ECHILD poll on our own child did not clear the stop ({case})");
    assert_eq!(signals_at_clear, 0, "a SIGKILL followed an ECHILD poll ({case})");
    assert!(!overdue, "the cleared stop was recorded overdue ({case})");
    assert_eq!(started, Ok(Ok("q".into())), "the start after the cleared stop failed ({case})");
    assert_eq!((signals_at_end, launches), (0, 2), "recovery signalled, or did not launch exactly one child ({case})");
}

/// S-196 ECHILD gate, stop thread: graceful stop and watchdog kill.
#[test]
fn echild_on_our_own_child_clears_the_stop_with_no_signal_on_the_stop_thread() {
    for graceful in [true, false] { echild_on_our_own_child_clears_the_stop_with_no_signal(false, graceful); }
}

/// S-196 ECHILD gate, refused stop-thread spawn: graceful stop and watchdog kill.
#[test]
fn echild_on_our_own_child_clears_the_stop_with_no_signal_on_the_fallback_stop() {
    for graceful in [true, false] { echild_on_our_own_child_clears_the_stop_with_no_signal(true, graceful); }
}

/// S-196 launch-failure path. A launch that fails after its spawn (here at the
/// pipe setup) ends the child it spawned through the same stop as every other
/// end: nothing waits on it under the state lock, it counts as pending, and
/// once its reap is held past the deadline a start is refused naming it and
/// launches nothing. The failing launch itself returns within the budget. After
/// the reap the next start launches one child. The first launch is the only one
/// that fails, so its request ids start at 1 for the replacement's load.
#[test]
fn a_launch_that_fails_after_the_spawn_leaves_its_unreaped_child_to_the_reaper() {
    let stop = HeldStop::with_child(r#"next; /bin/cat "$0/ack2.bin"; exec /bin/sleep 30"#, 1);
    let spawned = Arc::new(std::sync::atomic::AtomicU32::new(0));
    stop.mootai.lock().launch_fault = Some(spawned.clone());
    let began = Instant::now();
    let failed = stop.task(|child, _| child.backend(&descriptor("p"), None).map(|_| ())).recv_timeout(SETTLE);
    let failed_took = began.elapsed();
    let doomed = spawned.load(Ordering::Acquire);
    let refused = start_q(&stop).recv_timeout(SETTLE);
    let pending = stop.mootai.stops_pending();
    let launches = stop.mootai.child_launches();
    // A working launch from here on, so the start after the reap can succeed.
    stop.mootai.lock().launch_fault = None;
    stop.release();
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    let started = start_q(&stop).recv_timeout(SETTLE);
    let launches_after = stop.mootai.child_launches();
    assert!(matches!(failed, Ok(Err(MootAIFailure::Unavailable(_)))),
        "the failing launch did not return its Unavailable in time: {failed:?}");
    // The launch spawns /bin/sh before the injected fault, so the interval
    // contains a process start and the bound is `SETTLE`. The reap is held until
    // after this measurement, so a return inside the bound still shows the
    // launch did not wait on its child.
    assert!(failed_took < SETTLE, "the failing launch waited on its child: {failed_took:?}");
    assert_ne!(doomed, 0, "the launch fault was never reached");
    assert_eq!(refused, Ok(Err(MootAIFailure::PreviousChildNotExited {
        process_id: doomed, waited_seconds: REAP_DEADLINE.as_secs_f64() })),
        "the start after the failed launch was not refused naming its unreaped child");
    assert_eq!((pending, launches), (1, 0), "the unreaped child was not counted, or a start launched meanwhile");
    assert!(cleared, "the pending count did not clear within {SETTLE:?} of the release");
    assert_eq!(started, Ok(Ok("q".to_string())), "the start after the reap did not succeed");
    assert_eq!(launches_after, 1, "the start after the reap did not launch exactly one child");
}

/// S-196 unwind gate. A stop thread that unwinds before it confirmed its child's
/// reap (here a panic in the reap hold, on the first look of the kill phase)
/// must not release the pending count: the child is still resident. The stop
/// carries on as a retained stop: its next look sends the SIGKILL, a start is
/// refused once its reap deadline expires, and the count falls only with the
/// confirmed reap. The panic is on the stop's own thread, which no
/// `catch_unwind` in the test can wrap, so the gate observes what it leaves.
#[test]
fn a_stop_thread_that_unwinds_keeps_its_child_pending_until_the_reap_is_confirmed() {
    let stop = HeldStop::new();
    let looks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (counted, engaged) = (looks.clone(), stop.engaged.clone());
    stop.mootai.set_reap_hold(Arc::new(move || {
        if counted.fetch_add(1, Ordering::AcqRel) == 0 { panic!("injected panic in the reap hold"); }
        engaged.load(Ordering::Acquire)
    }));
    let mut owner = stop.load_p();
    let old_pid = stop.pid(1);
    owner.unload();
    let refused = start_q(&stop).recv_timeout(SETTLE);
    let pending = stop.mootai.stops_pending();
    let launches = stop.mootai.child_launches();
    let looked_again = looks.load(Ordering::Acquire) >= 2;
    stop.release();
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    let started = start_q(&stop).recv_timeout(SETTLE);
    assert_eq!(refused, Ok(Err(MootAIFailure::PreviousChildNotExited {
        process_id: old_pid, waited_seconds: REAP_DEADLINE.as_secs_f64() })),
        "an unwinding stop thread released its child without a confirmed reap");
    assert_eq!((pending, launches), (1, 1), "the count fell, or a child launched, before the reap was confirmed");
    assert!(looked_again, "nothing looked at the child again after its stop thread unwound");
    assert!(cleared, "the confirmed reap did not clear the pending count");
    assert_eq!(started, Ok(Ok("q".to_string())), "the start after the reap did not succeed");
}

/// A stop's unwind must not call user death-report code: a callback panic
/// there would abort instead of being catchable. This runs the real stop entry
/// on a joined thread, without a loaded child's idle watcher or pipe readers,
/// so only the unwinding stop and the next lifecycle call can drain the report.
/// The callback records the unwind flag rather than panicking and aborting the
/// test process when this regression is present.
#[test]
fn a_stop_thread_unwind_defers_death_reports_to_the_next_lifecycle_call() {
    let delivered = Arc::new(Mutex::new(Vec::new()));
    let recorded = delivered.clone();
    let report: MootAIDeathReport = Arc::new(move |package| {
        recorded.lock().unwrap().push((package.package_id.clone(), std::thread::panicking()));
    });
    let mootai = model_child("/bin/sleep", vec!["30".into()], MootAIChildLimits::new(0, 0), None, Some(report));
    mootai.set_graceful_exit(REAP_DEADLINE);
    let looks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    mootai.set_reap_hold(Arc::new(move || {
        if looks.fetch_add(1, Ordering::AcqRel) == 0 { panic!("injected stop unwind with a death report pending"); }
        false
    }));
    let process = Arc::new(Mutex::new(std::process::Command::new("/bin/sleep").arg("30").spawn().unwrap()));
    let process_id = process.lock().unwrap().id();
    let policy = {
        let mut st = mootai.lock();
        st.stops_pending = 1;
        st.reports.push(descriptor("p"));
        ReapPolicy::of(&st)
    };
    let shared = Arc::downgrade(&mootai.shared);
    let unwound = std::thread::spawn(move || run_stop(shared, process, process_id, None, policy)).join().is_err();
    let before_lifecycle = delivered.lock().unwrap().clone();
    // Raw inspection does not poll a retained stop or deliver its reports.
    let reports_pending = mootai.shared.state.lock().unwrap().reports.len();
    let _ = mootai.stops_pending();
    let after_lifecycle = delivered.lock().unwrap().clone();
    let cleared = within(SETTLE, || mootai.stops_pending() == 0);
    let after_reap = delivered.lock().unwrap().clone();
    assert!(unwound, "the stop thread never reached the injected unwind");
    assert!(before_lifecycle.is_empty(), "the unwind delivered user reports: {before_lifecycle:?}");
    assert_eq!(reports_pending, 1, "the unwind removed the pending death report");
    assert_eq!(after_lifecycle, vec![("p".to_string(), false)], "the next lifecycle call did not deliver the report outside the unwind");
    assert_eq!(after_reap, after_lifecycle, "the report was delivered more than once");
    assert!(cleared, "the confirmed reap did not clear the pending count");
}

/// A stop that unwinds after its SIGKILL must hand over both the signal and
/// the original reap deadline. The panic stamp precedes the handoff: a deadline
/// armed before the panic is no later than that stamp plus the reap period;
/// one restarted by the successor is later. That comparison of two stored
/// instants proves the successor kept the original deadline without any timing
/// window, so the refusal's delay after the kill is checked only from below (no
/// earlier than the reap period) and, from above, only against `SETTLE`, which
/// guards against a hang. The hold still reports running after the unwind: only
/// its release lets a poll confirm the exit.
#[test]
fn a_stop_thread_unwinding_after_its_kill_preserves_the_signal_and_reap_deadline() {
    let stop = HeldStop::new();
    let looks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let killed_at = Arc::new(Mutex::new(None));
    let panic_at = Arc::new(Mutex::new(None));
    let (counted, stamp, unwinding, engaged) = (looks.clone(), killed_at.clone(), panic_at.clone(), stop.engaged.clone());
    stop.mootai.set_reap_hold(Arc::new(move || {
        match counted.fetch_add(1, Ordering::AcqRel) {
            0 => { *stamp.lock().unwrap() = Some(Instant::now()); true }
            1 => {
                *unwinding.lock().unwrap() = Some(Instant::now());
                panic!("injected panic after the stop's SIGKILL");
            }
            _ => engaged.load(Ordering::Acquire),
        }
    }));
    let mut owner = stop.load_p();
    let old_pid = stop.pid(1);
    owner.unload();
    let refused = start_q(&stop).recv_timeout(SETTLE);
    let refused_at = Instant::now();
    let killed_at = killed_at.lock().unwrap().expect("the kill-phase first look never ran");
    let pending = stop.mootai.stops_pending();
    let launches = stop.mootai.child_launches();
    let signals_before_reap = stop.mootai.read(|st| st.signals_sent.load(Ordering::Acquire));
    let successor_deadline = stop.mootai.read(|st| st.fallback_stop.as_ref().and_then(|stop| stop.reap_deadline));
    let panic_at = *panic_at.lock().unwrap();
    let refused_again = start_q(&stop).recv_timeout(Duration::from_millis(500));
    stop.release();
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    let signals_after_reap = stop.mootai.read(|st| st.signals_sent.load(Ordering::Acquire));
    let started = start_q(&stop).recv_timeout(SETTLE);
    let refusal = Ok(Err(MootAIFailure::PreviousChildNotExited {
        process_id: old_pid, waited_seconds: REAP_DEADLINE.as_secs_f64() }));
    assert_eq!(signals_before_reap, 1, "the unwind handoff sent a second SIGKILL");
    assert_eq!(signals_after_reap, 1, "a later reap poll sent a second SIGKILL");
    assert_eq!(refused, refusal, "the start was not refused naming the unreaped child");
    assert_eq!(refused_again, refusal, "the refusal did not persist until the confirmed reap");
    let after_kill = refused_at.saturating_duration_since(killed_at);
    assert!(after_kill >= REAP_DEADLINE, "the start was refused before the original deadline: {after_kill:?}");
    let successor_deadline = successor_deadline.expect("the successor has no armed reap deadline");
    let panic_at = panic_at.expect("the second look never reached its panic");
    assert!(successor_deadline <= panic_at + REAP_DEADLINE, "the successor restarted the deadline after the panic");
    // The no-restart property is already proved without timing by the line
    // above (successor_deadline <= panic_at + REAP_DEADLINE), so this upper
    // bound only guards against a hang: it measures two thread wake-ups, which
    // a busy machine can delay.
    assert!(after_kill < SETTLE,
        "the refusal hung: refusal {after_kill:?}, deadline {:?}, panic {:?} after the kill",
        successor_deadline.saturating_duration_since(killed_at), panic_at.saturating_duration_since(killed_at));
    assert_eq!((pending, launches), (1, 1), "the count fell, or a child launched, before a confirmed reap");
    assert!(looks.load(Ordering::Acquire) >= 3, "the successor never polled after the unwind");
    assert!(cleared, "the confirmed reap did not clear the pending count");
    assert_eq!(started, Ok(Ok("q".to_string())), "the start after the reap did not succeed");
}

/// S-196 fallback deadline, busy handle. A retained stop whose child handle is
/// busy (another thread holds the `Child` mutex) cannot be looked at, so it can
/// neither kill nor read the exit. The reap deadline is armed all the same once
/// the kill phase is due: past it the start is refused naming the child, rather
/// than waiting for as long as the handle stays busy. The test holds the handle
/// for the whole stop and frees it before any assertion.
#[test]
fn a_busy_child_handle_does_not_postpone_a_fallback_stops_refusal() {
    let stop = HeldStop::new();
    stop.mootai.lock().fail_stop_spawn = true;
    let mut owner = stop.load_p();
    let old_pid = stop.pid(1);
    let process = stop.mootai.read(|st| Arc::clone(&st.child.as_ref().unwrap().process));
    let busy = process.lock().unwrap();
    owner.unload();
    let refused = start_q(&stop).recv_timeout(SETTLE);
    let armed = stop.mootai.read(|st| st.fallback_stop.as_ref().map(|retained| retained.reap_deadline.is_some()));
    drop(busy);
    stop.release();
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    let started = start_q(&stop).recv_timeout(SETTLE);
    assert_eq!(armed, Some(true), "the retained stop's reap deadline was not armed while its handle was busy");
    assert_eq!(refused, Ok(Err(MootAIFailure::PreviousChildNotExited {
        process_id: old_pid, waited_seconds: REAP_DEADLINE.as_secs_f64() })),
        "a busy child handle postponed the refusal");
    assert!(cleared, "the stop did not clear once the handle was free and the reap released");
    assert_eq!(started, Ok(Ok("q".to_string())), "the start after the reap did not succeed");
}
