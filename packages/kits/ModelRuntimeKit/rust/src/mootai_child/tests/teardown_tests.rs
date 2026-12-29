// codechi:test zit
//! The teardown's SIGKILLs and notices, the cleanup gate, and how a poll reads.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use super::test_support::*;
use super::super::*;

/// The line written for a child whose exit could not be polled says whether the
/// child was signalled, in both cases.
#[test]
fn a_poll_failure_notice_says_whether_the_child_was_signalled() {
    let error = std::io::Error::from_raw_os_error(libc::EIO);
    let unsignalled = poll_failure_notice(7, &error, false);
    let signalled = poll_failure_notice(7, &error, true);
    assert!(unsignalled.starts_with("mootai child 7: its exit could not be polled ("), "{unsignalled}");
    assert!(unsignalled.ends_with("it was not signalled and not reaped"), "{unsignalled}");
    assert!(signalled.starts_with("mootai child 7: its exit could not be polled ("), "{signalled}");
    assert!(signalled.ends_with("it was signalled earlier and not reaped"), "{signalled}");
}

/// The child of the cached-status gate: it records its pid, answers the load of
/// `p`, then waits for the test's `exit` file and exits with status 3 by itself.
const EXITING_CHILD: &str = r#"echo $$ > "$0/pid"; next; /bin/cat "$0/ack1.bin"; while [ ! -e "$0/exit" ]; do /bin/sleep 0.02; done; exit 3"#;

/// S-196 cleanup gate: `end_and_reap` on a child that the pipe reader has
/// already reaped. The child exits by itself after the test has cloned its
/// shared `Child` handle; no reap hold and no injected poll error are set, so
/// the pipe reader, reading the end of the child's output, polls the real
/// `Child::try_wait` through the handle and reaps it (or the stop that follows
/// does, through the same handle). The test waits until a bare-pid liveness
/// probe fails, which happens only after the reap, without polling the handle
/// itself. `end_and_reap` must then return the cached status, exit code 3; a
/// cleanup by bare pid finds no child left to wait for. No SIGKILL is sent.
#[test]
fn end_and_reap_after_the_pipe_reader_reaped_returns_the_cached_status() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack1.bin");
    let mootai = child_with(EXITING_CHILD, root, MootAIChildLimits::new(0, 0), None, None);
    let signals = mootai.lock().signals_sent.clone();
    // The load starts the child and returns after its answer, so its pid is on
    // file; the owner stays alive so no unload stops the child.
    let _owner = mootai.backend(&descriptor("p"), None).unwrap();
    // No fallback stop exists, so this `read` (a `lock`) polls nothing.
    let process = mootai.read(|st| Arc::clone(&st.child.as_ref().unwrap().process));
    let pid = std::fs::read_to_string(root.join("pid")).unwrap();
    std::fs::write(root.join("exit"), b"").unwrap();
    // A liveness probe by bare pid, on purpose: it neither signals nor reaps,
    // and `kill -0` succeeds on a zombie, so its failure shows the reap.
    let reaped = eventually(|| !std::process::Command::new("/bin/kill")
        .args(["-0", pid.trim()]).stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null()).status().unwrap().success());
    let ended = end_and_reap(&process);
    let sent = signals.load(Ordering::Acquire);
    assert!(reaped, "the exited child was not reaped through its handle");
    let status = ended.expect("end_and_reap did not return the cached status of the reaped child");
    assert_eq!(status.code(), Some(3), "end_and_reap returned {status:?}, not the child's own exit");
    assert_eq!(sent, 0, "the child's own exit was followed by a SIGKILL");
}

/// How many SIGKILLs the teardown of a child in `case` sends when every poll of
/// its kill phase reads the child still running (the reap hold). Each of the
/// teardown's looks goes through `kill_now`, whose `signalled` argument decides
/// whether a look that reads the child running sends the SIGKILL. A look with
/// `signalled` false sends one; with true, none. The hold stays engaged until
/// the teardown has handed the child to its detached reaper (the reaper's first
/// look is the end of the teardown's kill phase, so the count is final then),
/// and the gate then ends and reaps the real process itself (`end_and_reap`)
/// before it lets the reaper's polls read the OS, so no thread polls forever,
/// whether or not the teardown's SIGKILL was sent.
fn teardown_sigkills(case: &Teardown) -> usize {
    let dir = scratch();
    let engaged = Arc::new(AtomicBool::new(true));
    let reaper_looked = Arc::new(AtomicBool::new(false));
    let mut signals = None;
    let (mootai, process) = teardown_fixture(case, dir.path(), |mootai| {
        let (held, looked) = (engaged.clone(), reaper_looked.clone());
        mootai.set_graceful_exit(REAP_DEADLINE);
        mootai.set_reap_hold(Arc::new(move || {
            if std::thread::current().name() == Some("mootai-reap") { looked.store(true, Ordering::Release); }
            held.load(Ordering::Acquire)
        }));
        signals = Some(mootai.lock().signals_sent.clone());
    });
    let signals = signals.expect("the fixture sets its seams");
    drop(mootai);
    let reached = eventually(|| reaper_looked.load(Ordering::Acquire));
    let sent = signals.load(Ordering::Acquire);
    // The teardown's SIGKILL, when sent, is real: a running child's pipe reader
    // then reads the end and reaps the child through the handle, outside the
    // hold, so the gate never signals by pid. Once the hold is released the
    // reaper's next poll reads the cached exit and the reaper ends.
    let _ = end_and_reap(&process);
    engaged.store(false, Ordering::Release);
    assert!(reached, "the teardown never handed its unreaped child to the reaper");
    sent
}

/// R6 gate, the running child's teardown: a child running when the last clone
/// goes gets the one SIGKILL (`kill_now` is passed `signalled` false).
#[test]
fn a_teardown_of_a_running_child_sends_one_sigkill() {
    assert_eq!(teardown_sigkills(&Teardown::Running), 1, "the teardown of a running child did not send one SIGKILL");
}

/// R6 gate, a retained stop that has not signalled: the teardown's first look
/// reads the child running and sends the one SIGKILL (`stop.signalled` false).
#[test]
fn a_teardown_of_a_retained_stop_that_has_not_signalled_sends_one_sigkill() {
    assert_eq!(teardown_sigkills(&Teardown::Retained { signalled: false }), 1,
        "the teardown of an unsignalled retained stop did not send one SIGKILL");
}

/// R6 gate, a retained stop that has signalled: the teardown sends no second
/// SIGKILL although its look reads the child running (`stop.signalled` true).
#[test]
fn a_teardown_of_a_retained_stop_that_has_signalled_sends_no_second_sigkill() {
    assert_eq!(teardown_sigkills(&Teardown::Retained { signalled: true }), 0,
        "the teardown of a signalled retained stop sent a second SIGKILL");
}

/// Names which teardown the re-executed run of
/// `a_teardown_poll_failure_notice_says_whether_the_child_was_signalled` performs.
const NOTICE_CASE: &str = "MOOTAI_TEARDOWN_NOTICE_CASE";

/// R6 gate, the notice a teardown writes. The line goes to standard error from
/// inside `kill_now`, which the test cannot redirect, so the gate runs this
/// test binary again on this one test with `NOTICE_CASE` set and reads what it
/// wrote. The re-executed run tears a child down whose every poll fails with
/// EIO, so no SIGKILL is sent and the notice is the only effect. The notice must
/// say that a running child's teardown signalled nothing and that a retained
/// stop's teardown follows the SIGKILL the stop already sent, so it takes the
/// `signalled` the teardown actually holds, not a constant.
#[test]
fn a_teardown_poll_failure_notice_says_whether_the_child_was_signalled() {
    if let Some(case) = std::env::var_os(NOTICE_CASE) {
        let case = if case == "retained_signalled" { Teardown::Retained { signalled: true } } else { Teardown::Running };
        let dir = scratch();
        let (mootai, process) = teardown_fixture(&case, dir.path(), |mootai| {
            mootai.set_graceful_exit(REAP_DEADLINE);
            mootai.lock().reap_error = Some(Arc::new(|| Some(libc::EIO)));
        });
        let shared = Arc::downgrade(&mootai.shared);
        drop(mootai);
        let dropped = within(SETTLE, || shared.strong_count() == 0);
        // The failed poll signalled and reaped nothing, so the process is still
        // running; the gate ends and reaps it through the handle, never by pid.
        let _ = end_and_reap(&process);
        assert!(dropped, "the child's shared state was not dropped");
        return;
    }
    for (case, ending) in [("running", "it was not signalled and not reaped"),
                           ("retained_signalled", "it was signalled earlier and not reaped")] {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["a_teardown_poll_failure_notice_says_whether_the_child_was_signalled", "--test-threads=1", "--nocapture"])
            .env(NOTICE_CASE, case)
            .output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        let notices: Vec<&str> = stderr.lines().filter(|line| line.contains("its exit could not be polled")).collect();
        assert!(output.status.success(), "the re-executed teardown ({case}) failed: {stderr}");
        assert_eq!(notices.len(), 1, "the teardown ({case}) wrote {} poll-failure notices: {stderr}", notices.len());
        assert!(notices[0].ends_with(ending), "the teardown ({case}) wrote {:?}, not a notice ending {ending:?}", notices[0]);
    }
}

/// How a stop reads one poll: an exit status or ECHILD is an exit, no status is
/// a child still running, and every other error leaves the exit unknown.
#[test]
fn a_poll_reads_as_an_exit_only_for_a_status_or_echild() {
    use std::os::unix::process::ExitStatusExt;
    let failed = |errno: i32| Polled::of(Err(std::io::Error::from_raw_os_error(errno)));
    assert!(matches!(Polled::of(Ok(Some(std::process::ExitStatus::from_raw(0)))), Polled::Exited));
    assert!(matches!(Polled::of(Ok(None)), Polled::Running));
    assert!(matches!(failed(libc::ECHILD), Polled::Exited), "ECHILD on our own child is another process's reap");
    for errno in [libc::EIO, libc::EINTR, libc::EINVAL, libc::ESRCH] {
        assert!(matches!(failed(errno), Polled::Failed(_)), "errno {errno} must leave the exit unknown");
    }
}
