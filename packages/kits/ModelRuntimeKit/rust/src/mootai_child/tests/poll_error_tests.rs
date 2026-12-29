// codechi:test zit
//! A poll error is no exit and allows no SIGKILL; a watchdog kill and a death with the reap held.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use crate::ModelRuntimeBackend;
use super::test_support::*;
use super::super::*;

/// One case of the S-196 F3 gate: a stop (graceful, or a watchdog kill) on the
/// stop thread or, with `fallback`, on a refused stop-thread spawn, whose every
/// poll fails with EIO, an error that is not ECHILD (ECHILD clears the stop:
/// `echild_on_our_own_child_clears_the_stop_with_no_signal`). Such an error does
/// not say whether the pid is still this process's child, and it may have been
/// reused, so no SIGKILL may follow it: the stop stays pending, a
/// start is refused within its bound and launches nothing. Once polls succeed
/// again, the first poll that reads the child running sends the one SIGKILL,
/// and the released reap clears the stop for one new launch. The injected error
/// is tied to the fixture's hold, so its emergency release and its drop end it.
fn a_poll_error_before_the_kill_sends_no_signal(fallback: bool, graceful: bool) {
    let stop = HeldStop::for_stop(graceful);
    let failing = Arc::new(AtomicBool::new(true));
    let signals = {
        let (injected, engaged) = (failing.clone(), stop.engaged.clone());
        let mut st = stop.mootai.lock();
        st.fail_stop_spawn = fallback;
        st.reap_error = Some(Arc::new(move ||
            (injected.load(Ordering::Acquire) && engaged.load(Ordering::Acquire)).then_some(libc::EIO)));
        st.signals_sent.clone()
    };
    // Loaded first in both cases: the watchdog arm's owner stays alive to the end of the case.
    let mut owner = stop.load_p();
    let stopped = if graceful {
        stop.task(move |_, _| { owner.unload(); Ok(()) })
    } else {
        watchdog_request(&stop, Duration::from_millis(100))
    }.recv_timeout(SETTLE);
    let refused = start_q(&stop).recv_timeout(SETTLE);
    let signals_while_failing = signals.load(Ordering::Acquire);
    let pending_while_failing = stop.mootai.stops_pending();
    let launches_while_failing = stop.mootai.child_launches();
    let old_pid = stop.pid(1);
    failing.store(false, Ordering::Release);
    // Each look goes through `lock`, which polls a fallback stop, so the gate
    // does not depend on the idle watcher's looks, at most 1 s apart (its own
    // progress is s196_fault_a_failed_stop_thread_spawn_keeps_lifecycle_kills_pending's,
    // which reads the state directly); `SETTLE` covers thread wake-up delay.
    let signalled = within(SETTLE, || stop.mootai.read(|_| signals.load(Ordering::Acquire) == 1));
    let pending_while_held = stop.mootai.stops_pending();
    stop.release();
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    let started = start_q(&stop).recv_timeout(SETTLE);
    let signals_after = signals.load(Ordering::Acquire);
    let launches_after = stop.mootai.child_launches();
    let case = format!("fallback={fallback} graceful={graceful}");
    assert_eq!(signals_while_failing, 0, "a SIGKILL followed a failed poll ({case})");
    assert!(stopped.is_ok(), "the stop blocked its caller ({case}): {stopped:?}");
    assert_eq!(refused, Ok(Err(MootAIFailure::PreviousChildNotExited {
        process_id: old_pid, waited_seconds: REAP_DEADLINE.as_secs_f64() })), "the start was not refused ({case})");
    assert_eq!((pending_while_failing, launches_while_failing), (1, 1), "uncertain polls released the child ({case})");
    assert!(signalled, "no SIGKILL after polls succeeded again ({case})");
    assert_eq!(pending_while_held, 1, "the stop cleared before its reap ({case})");
    assert!(cleared, "the released reap did not clear the stop ({case})");
    assert_eq!(started, Ok(Ok("q".into())), "the start after the reap failed ({case})");
    assert_eq!((signals_after, launches_after), (1, 2), "recovery signalled or launched more than once ({case})");
}

/// S-196 F3 gate, stop thread: graceful stop and watchdog kill.
#[test]
fn s196_f3_a_poll_error_before_the_kill_sends_no_signal_on_the_stop_thread() {
    for graceful in [true, false] { a_poll_error_before_the_kill_sends_no_signal(false, graceful); }
}

/// S-196 F3 gate, refused stop-thread spawn: graceful stop and watchdog kill.
#[test]
fn s196_f3_a_poll_error_before_the_kill_sends_no_signal_on_the_fallback_stop() {
    for graceful in [true, false] { a_poll_error_before_the_kill_sends_no_signal(true, graceful); }
}

#[test]
fn s196_f3_teardown_sends_no_signal_after_a_poll_error() {
    for signalled_first in [true, false] {
        let dir = scratch();
        let root = dir.path().to_path_buf();
        frames(&[ack(1, "p")], &root, "ack1.bin");
        frames(&[ack(2, "q")], &root, "ack2.bin");
        let mootai = child_with(HELD_CHILD, &root, MootAIChildLimits::new(0, 0), None, None);
        mootai.set_graceful_exit(REAP_DEADLINE);
        mootai.set_reap_hold(Arc::new(|| true));
        let failing = Arc::new(AtomicBool::new(!signalled_first));
        let signals = {
            let injected = failing.clone();
            let mut st = mootai.lock();
            st.fail_stop_spawn = true;
            st.reap_error = Some(Arc::new(move || injected.load(Ordering::Acquire).then_some(libc::EIO)));
            st.signals_sent.clone()
        };
        let mut owner = mootai.backend(&descriptor("p"), None).unwrap();
        // No fallback stop exists yet, so this `read` (a `lock`) polls nothing.
        let process = mootai.read(|st| Arc::clone(&st.child.as_ref().unwrap().process));
        owner.unload();
        // Each look goes through `read`, whose `lock` polls the fallback stop.
        let reached = if signalled_first {
            within(SETTLE, || mootai.read(|_| signals.load(Ordering::Acquire) == 1))
        } else {
            // Every poll fails, so the kill phase's first look sends nothing; the
            // reap deadline is armed after that look, and the stop is recorded
            // overdue once the deadline has passed. A recorded overdue stop
            // therefore shows the look ran and the deadline expired.
            within(SETTLE, || mootai.read(|st| st.overdue_stop.is_some()))
        };
        failing.store(true, Ordering::Release);
        let before_teardown = signals.load(Ordering::Acquire);
        let retained = mootai.read(|st| st.fallback_stop.is_some());
        let shared = Arc::downgrade(&mootai.shared);
        drop(owner);
        drop(mootai);
        let dropped = within(SETTLE, || shared.strong_count() == 0);
        let resignalled = within(Duration::from_millis(300), || signals.load(Ordering::Acquire) > before_teardown);
        let after_teardown = signals.load(Ordering::Acquire);
        // The counters are read, so ending the child now changes no measurement.
        // Through the handle the child is either unreaped (its pid is still this
        // process's own) or already reaped by the pipe reader with the status
        // cached, so neither the kill nor the wait can reach a reused pid.
        let _ = end_and_reap(&process);
        let case = format!("signalled_first={signalled_first}");
        assert!(reached, "the fallback never reached its kill phase ({case})");
        assert_eq!(before_teardown, usize::from(signalled_first), "a SIGKILL followed a failed poll ({case})");
        assert!(retained, "the fallback stop was not retained for teardown ({case})");
        assert!(dropped, "the child's shared state was not dropped ({case})");
        assert!(!resignalled, "the teardown signalled after a poll error ({case}): {after_teardown} SIGKILLs");
    }
}

/// S-196 gate D3, watchdog. A request past its watchdog kills the child, and
/// the child's reap is held past its deadline: the watchdog does not wait on
/// the killed child, the pending count stays raised, a start is refused with
/// `PreviousChildNotExited` naming the killed child and launches nothing, and
/// after the release the next start launches one child.
#[test]
fn a_watchdog_kill_with_the_reap_held_refuses_a_start_until_the_child_is_reaped() {
    let stop = HeldStop::for_stop(false);
    let _owner = stop.load_p();
    let began = Instant::now();
    let timed_out = watchdog_request(&stop, Duration::from_millis(300)).recv_timeout(SETTLE);
    let watchdog_took = began.elapsed();
    let old_pid = stop.pid(1);
    let refusal = start_q(&stop).recv_timeout(SETTLE);
    let pending_while_held = stop.mootai.stops_pending();
    let launches_while_held = stop.mootai.child_launches();
    // The release comes before any assertion, so a failure leaves no reap held.
    stop.release();
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    let started = start_q(&stop).recv_timeout(SETTLE);
    let launches_after = stop.mootai.child_launches();
    assert!(matches!(timed_out, Ok(Err(MootAIFailure::TimedOut(_)))),
        "the request did not end at its watchdog: {timed_out:?}");
    assert!(watchdog_took < Duration::from_secs(1), "the watchdog waited on the killed child: {watchdog_took:?}");
    assert_eq!(refusal, Ok(Err(MootAIFailure::PreviousChildNotExited {
        process_id: old_pid, waited_seconds: REAP_DEADLINE.as_secs_f64() })), "the start was not refused naming the killed child");
    assert_eq!(pending_while_held, 1, "the pending count fell while the killed child was unreaped");
    assert_eq!(launches_while_held, 1, "a child launched while the killed child was unreaped");
    assert!(cleared, "the pending count did not clear within {SETTLE:?} of the release");
    assert_eq!(started, Ok(Ok("q".to_string())), "the start after the release did not succeed");
    assert_eq!(launches_after, 2, "the start after the release did not launch exactly one child");
}

/// S-196 gate D3, death. A child that exits on its own (its pipe ends) while
/// the reap is held past its deadline: the resend of the request it held is
/// refused with `PreviousChildNotExited` naming it, and launches nothing; the
/// count stays raised; after the release the next start launches one child.
#[test]
fn a_death_with_the_reap_held_refuses_a_start_until_the_child_is_reaped() {
    let stop = HeldStop::with_child(DYING_CHILD, 3);
    let _owner = stop.load_p();
    let old_pid = stop.pid(1);
    let began = Instant::now();
    let resent = stop.task(|child, cancelled| child.classify("p", &request(), &cancelled)).recv_timeout(SETTLE);
    let refusal_took = began.elapsed();
    let launches_while_held = stop.mootai.child_launches();
    let pending_while_held = stop.mootai.stops_pending();
    // The release comes before any assertion, so a failure leaves no reap held.
    stop.release();
    let cleared = within(SETTLE, || stop.mootai.stops_pending() == 0);
    let started = start_q(&stop).recv_timeout(SETTLE);
    let launches_after = stop.mootai.child_launches();
    assert_eq!(resent, Ok(Err(MootAIFailure::PreviousChildNotExited {
        process_id: old_pid, waited_seconds: REAP_DEADLINE.as_secs_f64() })), "the resend was not refused naming the dead child");
    // The interval contains the dying child's `next` (process starts), so the
    // bound is `SETTLE`, not `REFUSAL_WITHIN`. The reap stays held until after
    // this measurement, so a refusal inside the bound still shows the resend did
    // not wait on the held reap.
    assert!(refusal_took < SETTLE, "the refusal took {refusal_took:?}");
    assert_eq!(launches_while_held, 1, "a child launched while the dead child was unreaped");
    assert_eq!(pending_while_held, 1, "the pending count fell while the dead child was unreaped");
    assert!(cleared, "the pending count did not clear within {SETTLE:?} of the release");
    assert_eq!(started, Ok(Ok("q".to_string())), "the start after the release did not succeed");
    assert_eq!(launches_after, 2, "the start after the release did not launch exactly one child");
}
