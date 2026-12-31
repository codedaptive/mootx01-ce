use std::cell::{Cell, RefCell};
use std::process::ExitCode;
use std::rc::Rc;

use crate::commands::upgrade_agents_hold::UpgradeAgentsHold;
use super::super::stats_store_upgrade_routes::StatsStoreUpgradeRoutes as Routes;
use super::super::{after_reexec, run_estate_route, EstateRoute, EstateStep, ReexecOutcome, StepCause, StepRefusal};
use super::*;

#[test]
fn upgrade_stats_store_step_uses_manager_path_and_reports_only_changes_and_errors() {
    let config = Path::new("config");
    let default = config.join("moot-mgr").join("stats.sqlite");
    let custom = Path::new("custom.sqlite");
    let failure = persistence_kit::StorageError::BackendError { underlying: "busy".into() };
    for (setting, expected_path, report, success, line) in [
        (Some("custom.sqlite"), custom, Ok(StatsStoreUpgrade { from_version: 5, to_version: 7 }),
            true, "  ✓ stats store: ObserverSink 5 → 7\n"),
        (None, default.as_path(), Ok(StatsStoreUpgrade { from_version: 0, to_version: 0 }), true, ""),
        (None, default.as_path(), Ok(StatsStoreUpgrade { from_version: 7, to_version: 7 }), true, ""),
        (None, default.as_path(), Err(StatsStoreUpgradeError::Storage(failure)),
            false, "  ✗ stats store: backend error: busy\n"),
    ] {
        let mut out = Vec::new();
        let result = upgrade_stats_store_with(config, setting.map(String::from), &mut out, |path, admission| {
            assert_eq!(Path::new(path), expected_path);
            assert!(admission.is_some());
            report
        });
        assert_eq!(result, success);
        assert_eq!(out, line.as_bytes());
    }
}

#[test]
fn stats_store_upgrade_runs_once_before_estates_even_on_failure() {
    for stats_ok in [true, false] {
        let stats_calls = Cell::new(0);
        let mut steps = Vec::new();
        let result = run_estate_route(
            EstateRoute::Convergence,
            |work| stats_store_upgrade(
                || {
                    stats_calls.set(stats_calls.get() + 1);
                    stats_ok
                },
                || Some(work()),
            ),
            &mut |step| {
                assert_eq!(stats_calls.get(), 1);
                steps.push(step);
                Ok(())
            },
        );
        assert_eq!(stats_calls.get(), 1);
        assert_eq!(steps.pop(), Some(EstateStep::CorpusCountsMigration));
        assert_eq!(steps.as_slice(), super::super::CONVERGENCE_STEPS);
        match stats_ok {
            true => assert!(result.is_ok()),
            false => assert!(matches!(result, Err(UpgradeFailure::StatsStore))),
        }
    }
}

#[test]
fn stats_store_upgrade_selects_plain_registered_and_placed_child_only() {
    for (backfill, transient, child, check, expected) in [
        (false, false, false, false, Routes::Plain),
        (false, true, false, false, Routes::EstateOnly),
        (true, false, false, false, Routes::EstateOnly),
        (false, false, false, true, Routes::Check),
        (false, false, true, false, Routes::PlacedChild),
    ] {
        assert_eq!(Routes::select(backfill, transient, child, check), expected);
    }
}

#[test]
fn stats_store_upgrade_runs_in_placed_child_or_fallback_never_both() {
    for launched in [true, false] {
        let calls = Cell::new(0);
        let converge = || stats_store_upgrade(
            || {
                calls.set(calls.get() + 1);
                true
            },
            || Some(Ok(())),
        ).unwrap();
        let outcome = if launched {
            assert_eq!(Routes::select(false, false, true, false), Routes::PlacedChild);
            converge().unwrap();
            ReexecOutcome::Converged
        } else {
            ReexecOutcome::Unlaunchable(StepCause::Refused(StepRefusal::Invariant("launch".into())))
        };
        after_reexec(outcome, converge).unwrap();
        assert_eq!(calls.get(), 1);
    }
}

#[test]
fn stats_store_upgrade_already_current_holds_until_estates_finish_unless_no_restart() {
    for no_restart in [false, true] {
        let events = Rc::new(RefCell::new(Vec::new()));
        let stop = Rc::clone(&events);
        let restart = Rc::clone(&events);
        let hold = if no_restart {
            assert!(crate::commands::upgrade_agents_hold_platform::platform_agents_hold(true).is_none());
            None
        } else {
            Some(UpgradeAgentsHold {
                label: "daemon".into(),
                stop_daemon: Box::new(move || { stop.borrow_mut().push("stop"); true }),
                restart: Box::new(move || restart.borrow_mut().push("restart")),
            })
        };
        let code = Routes::already_current(hold, no_restart, |skip_restart| {
            assert!(skip_restart);
            stats_store_upgrade(
                || { events.borrow_mut().push("stats"); true },
                || { events.borrow_mut().push("estates"); Some(Ok(())) },
            ).unwrap()
        });
        assert_eq!(code, ExitCode::SUCCESS);
        let expected: &[&str] = if no_restart { &["stats", "estates"] }
            else { &["stop", "stats", "estates", "restart"] };
        assert_eq!(events.borrow().as_slice(), expected);
    }
}

#[test]
fn stats_store_upgrade_preserves_hold_refusal_and_estate_failure() {
    assert!(stats_store_upgrade(|| false, || None).is_none());
    let failure = UpgradeFailure::EstateStep {
        step: EstateStep::Schema,
        cause: StepCause::Refused(StepRefusal::NotAnEstate),
    };
    assert!(matches!(stats_store_upgrade(|| false, || Some(Err(failure))),
        Some(Err(UpgradeFailure::EstateStep {
            step: EstateStep::Schema,
            cause: StepCause::Refused(StepRefusal::NotAnEstate),
        }))
    ));
}
