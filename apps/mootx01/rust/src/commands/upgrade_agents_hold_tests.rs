// codechi:test zit
//! Twin of the Swift port's `UpgradeAgentsHoldTests` for the daemon-only
//! hold: stop order and lines, one restart after the body, after a refused
//! stop (body not run) and after a panicking body.

use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

use super::UpgradeAgentsHold;
use crate::commands::stop_refused::StopRefused;

const STOPPING: &str = "Stopping background services before placing binaries…";

/// How the body ends in one row.
#[derive(Debug, Clone, Copy)]
enum Body {
    Returns,
    Panics,
}

#[test]
fn around_stops_runs_and_restarts_once() {
    let rows: [(bool, Body, Option<Result<i32, StopRefused>>, &[&str]); 3] = [
        (true, Body::Returns, Some(Ok(42)),
            &[STOPPING, "daemon", "  ✓ resident daemon stopped (mootx01.service)", "body", "restart"]),
        (false, Body::Returns, Some(Err(StopRefused { labels: vec!["mootx01.service".into()] })),
            &[STOPPING, "daemon", "  ✗ resident daemon would not stop (mootx01.service)", "restart"]),
        (true, Body::Panics, None,
            &[STOPPING, "daemon", "  ✓ resident daemon stopped (mootx01.service)", "body", "restart"]),
    ];
    for (stop_ok, body, expected, events) in rows {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let (stop_log, restart_log, emit_log, body_log) = (log.clone(), log.clone(), log.clone(), log.clone());
        let hold = UpgradeAgentsHold {
            label: "mootx01.service".into(),
            stop_daemon: Box::new(move || {
                stop_log.borrow_mut().push("daemon".into());
                stop_ok
            }),
            restart: Box::new(move || restart_log.borrow_mut().push("restart".into())),
        };
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            hold.around(&mut |line| emit_log.borrow_mut().push(line.into()), || {
                body_log.borrow_mut().push("body".into());
                if let Body::Panics = body {
                    panic!("body failed");
                }
                42
            })
        }));
        assert_eq!(outcome.ok(), expected, "{stop_ok} {body:?}");
        assert_eq!(*log.borrow(), events, "{stop_ok} {body:?}");
    }
}

#[test]
fn stop_refused_text() {
    let refused = StopRefused { labels: vec!["mootx01.service".into()] };
    assert_eq!(
        refused.to_string(),
        "the background services would not stop (mootx01.service), so no binary was placed; they were restarted"
    );
    let two = StopRefused { labels: vec!["mootx01".into(), "mootx01-mgr".into()] };
    assert_eq!(
        two.to_string(),
        "the background services would not stop (mootx01, mootx01-mgr), so no binary was placed; they were restarted"
    );
}
