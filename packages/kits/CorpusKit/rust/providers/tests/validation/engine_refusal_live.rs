#![cfg(target_os = "macos")]
//! The engine-refusal log read against this process's real unified log
//! (`/usr/bin/log show`), through the `test-seams` accessors in
//! `corpus_kit_providers::engine_refusal::test_seams`.
use std::time::Instant;

use corpus_kit_providers::engine_refusal::refusal_in;
use corpus_kit_providers::engine_refusal::test_seams::{logging_switched_off, read_with_canary};

/// The real reader proves the log is live: its canary reads back (here,
/// with nothing refused, the read is clean, not an error).
#[test]
fn the_real_log_reads_back_its_canary() {
    // Skips only where it cannot run: logging switched off in this process.
    if logging_switched_off(std::env::var("OS_ACTIVITY_MODE").ok().as_deref()) { return; }
    assert_eq!(read_with_canary(Instant::now()).map(|lines| refusal_in(&lines)), Ok(None));
}

#[test]
fn a_log_switched_off_by_any_value_is_unreadable() {
    if std::env::var("ENGINE_REFUSAL_CHILD").as_deref() == Ok("1") {
        let read = read_with_canary(Instant::now());
        assert_eq!(read, Err("the canary written to the process log did not read back".into()));
        return;
    }
    let exe = std::env::current_exe().unwrap();
    // Every value measured to switch logging off, each through the canary alone.
    let children: Vec<_> = ["disable", "off"].into_iter().map(|off| {
        let child = std::process::Command::new(&exe)
            .args(["--exact", "a_log_switched_off_by_any_value_is_unreadable", "--nocapture"])
            .env("ENGINE_REFUSAL_CHILD", "1").env("OS_ACTIVITY_MODE", off)
            .spawn().unwrap();
        (off, child)
    }).collect();
    for (off, mut child) in children {
        assert!(child.wait().unwrap().success(), "{off}");
    }
}
