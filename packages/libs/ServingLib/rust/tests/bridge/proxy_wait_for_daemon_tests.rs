// codechi:test zit
use std::time::Duration;

use serving_lib::{proxy_wait_for_daemon as wait_for_daemon, FrameReply};

use super::bridge_fakes::RecordingLogger;
use super::support::probe_profile;

#[test]
fn proxy_wait_for_daemon() {
    let note = "probe proxy: daemon not up yet at http://127.0.0.1:4242 — waiting (large estates take ~30 s to start)";
    let give_up = "probe proxy: daemon not responding at http://127.0.0.1:4242 after 2 min — is probe running? (start with: probe serve --http 4242)";
    let rows = [
        ("up on attempt 1", 0, 1, 0, vec![], true),
        ("up on attempt 11", 10, 11, 10, vec![note], true),
        ("never up", 240, 240, 239, vec![note, give_up], false),
    ];
    let mut errors = Vec::new();
    for (name, failures, posts, sleeps, lines, expected) in rows {
        let mut calls = Vec::new();
        let mut durations = Vec::new();
        let logger = RecordingLogger::default();
        let result = wait_for_daemon(
            "http://127.0.0.1:4242",
            &mut |endpoint, body| {
                calls.push((endpoint.to_string(), body.to_vec()));
                if calls.len() <= failures {
                    Err("daemon down".into())
                } else {
                    Ok(FrameReply { status: None, body: vec![] })
                }
            },
            &mut |duration| {
                durations.push(duration);
                Ok(())
            },
            &logger,
            &probe_profile(),
        );
        if result != expected {
            errors.push(format!("{name}: result {result:?}, expected {expected:?}"));
        }
        if calls != vec![("http://127.0.0.1:4242".to_string(), b"{}".to_vec()); posts] {
            errors.push(format!("{name}: unexpected probe calls: {calls:?}"));
        }
        if durations != vec![Duration::from_millis(500); sleeps] {
            errors.push(format!("{name}: unexpected sleeps: {durations:?}"));
        }
        if logger.lines() != lines {
            errors.push(format!("{name}: unexpected log lines: {:?}", logger.lines()));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
