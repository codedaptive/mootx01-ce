// codechi:test rit
//! Unit tests for `run_with_dreaming_state`.

use std::cell::Cell;
use std::collections::BTreeMap;

use genius_locus_kit::GeniusLocusKitError;
use neuron_kit::dreaming_cycle::{DreamingDaemonState, DreamingPolicyLoadError, DreamingPolicyStore};
use neuron_kit::solver_bandit::Arm;
use neuron_kit::{DreamingPolicy, DreamingTriggerMode, SolverBandit};

use super::run_with_dreaming_state;
use super::super::DreamRunError;

#[derive(Default)]
struct CountingStore {
    policy: Option<DreamingPolicy>,
    policy_error: Option<DreamingPolicyLoadError>,
    bandit: Option<SolverBandit>,
    state: Option<DreamingDaemonState>,
    loads: Cell<usize>,
    writes: usize,
}

impl DreamingPolicyStore for CountingStore {
    fn try_load_policy(&self) -> Result<Option<DreamingPolicy>, DreamingPolicyLoadError> {
        match &self.policy_error {
            Some(error) => Err(error.clone()),
            None => Ok(self.policy),
        }
    }

    fn save_policy(&mut self, policy: DreamingPolicy) {
        self.writes += 1;
        self.policy = Some(policy);
    }

    fn load_bandit(&self) -> Option<SolverBandit> {
        self.bandit.clone()
    }

    fn save_bandit(&mut self, bandit: SolverBandit) {
        self.writes += 1;
        self.bandit = Some(bandit);
    }

    fn load_daemon_state(&self) -> Option<DreamingDaemonState> {
        self.loads.set(self.loads.get() + 1);
        self.state.clone()
    }

    fn save_daemon_state(&mut self, state: DreamingDaemonState) {
        self.writes += 1;
        self.state = Some(state);
    }
}

fn persisted_state(cycle_count: i64) -> DreamingDaemonState {
    DreamingDaemonState {
        last_timer_fire_epoch_secs: Some(1000.0),
        proposed_keys: vec!["a|b".into()],
        last_reindex_vocab: 3,
        consolidated: BTreeMap::from([("a|b".into(), 0.75)]),
        cycle_count,
        co_recall_counts: BTreeMap::from([("a|b".into(), 2)]),
        last_theta_run_epoch_secs: Some(900.0),
        last_beta_run_epoch_secs: Some(800.0),
        last_omega_run_epoch_secs: Some(700.0),
        last_co_recalled_epoch_secs: BTreeMap::from([("a|b".into(), 600.0)]),
    }
}

#[test]
fn unchanged_restored_run_writes_nothing() {
    let mut store = CountingStore {
        state: Some(persisted_state(7)),
        ..Default::default()
    };

    run_with_dreaming_state(&mut store, |daemon, _| {
        let state = daemon.daemon_state();
        assert_eq!(state.last_timer_fire_epoch_secs, Some(1000.0));
        assert_eq!(state.proposed_keys, vec!["a|b"]);
        assert_eq!(state.last_reindex_vocab, 3);
        assert_eq!(state.consolidated, BTreeMap::from([("a|b".into(), 0.75)]));
        assert_eq!(state.cycle_count, 7);
        assert_eq!(state.co_recall_counts, BTreeMap::from([("a|b".into(), 2)]));
        assert_eq!(state.last_theta_run_epoch_secs, Some(900.0));
        assert_eq!(state.last_beta_run_epoch_secs, Some(800.0));
        assert_eq!(state.last_omega_run_epoch_secs, Some(700.0));
        assert_eq!(state.last_co_recalled_epoch_secs, BTreeMap::from([("a|b".into(), 600.0)]));
        Ok(())
    }).unwrap();
    assert_eq!(store.writes, 0);
    assert_eq!(store.loads.get(), 1);
}

#[test]
fn changed_restored_run_writes_once() {
    let mut store = CountingStore {
        state: Some(persisted_state(7)),
        ..Default::default()
    };

    run_with_dreaming_state(&mut store, |daemon, _| {
        daemon.restore_state(persisted_state(8));
        Ok(())
    }).unwrap();
    assert_eq!(store.writes, 1);
    assert_eq!(store.state.as_ref().map(|state| state.cycle_count), Some(8));
}

#[test]
fn fresh_run_writes_once_then_unchanged_run_does_not_write() {
    let mut store = CountingStore::default();

    run_with_dreaming_state(&mut store, |daemon, _| {
        let state = daemon.daemon_state();
        assert_eq!(state.last_timer_fire_epoch_secs, None);
        assert!(state.proposed_keys.is_empty());
        assert_eq!(state.last_reindex_vocab, -1);
        assert_eq!(state.cycle_count, 0);
        Ok(())
    }).unwrap();
    assert_eq!(store.writes, 1);
    assert_eq!(store.state.as_ref().map(|state| state.last_reindex_vocab), Some(-1));
    assert_eq!(store.state.as_ref().map(|state| state.cycle_count), Some(0));

    run_with_dreaming_state(&mut store, |_, _| Ok(())).unwrap();
    assert_eq!(store.writes, 1);
}

#[test]
fn closure_runs_once_and_its_return_value_is_preserved() {
    let mut store = CountingStore::default();
    let mut calls = 0;

    let result = run_with_dreaming_state(&mut store, |_, _| {
        calls += 1;
        Ok(42usize)
    });
    assert_eq!(calls, 1);
    assert_eq!(result, Ok(42));

    let mut store = CountingStore::default();
    let result = run_with_dreaming_state(&mut store, |_, _| {
        Err::<usize, _>(DreamRunError::AfterOpen("cycle failed".into()))
    });
    assert_eq!(result, Err(DreamRunError::AfterOpen("cycle failed".into())));
    assert_eq!(store.writes, 1);
}

#[test]
fn persisted_policy_reaches_the_daemon() {
    let mut store = CountingStore {
        policy: Some(DreamingPolicy { min_attempts: 17, ..DreamingPolicy::default() }),
        ..Default::default()
    };

    run_with_dreaming_state(&mut store, |daemon, _| {
        assert_eq!(daemon.policy.min_attempts, 17);
        Ok(())
    }).unwrap();
}

#[test]
fn persisted_bandit_reaches_the_daemon() {
    let mut store = CountingStore {
        bandit: Some(SolverBandit {
            arms: vec![
                Arm { mode: DreamingTriggerMode::Timer, alpha: 4.0, beta: 2.0 },
                Arm { mode: DreamingTriggerMode::Event, alpha: 3.0, beta: 5.0 },
                Arm { mode: DreamingTriggerMode::Hybrid, alpha: 6.0, beta: 7.0 },
            ],
        }),
        ..Default::default()
    };

    run_with_dreaming_state(&mut store, |daemon, _| {
        let bandit = daemon.current_bandit();
        assert_eq!(bandit.arms.len(), 3);
        assert_eq!(bandit.arms[0].alpha, 4.0);
        assert_eq!(bandit.arms[0].beta, 2.0);
        assert_eq!(bandit.arms[1].alpha, 3.0);
        assert_eq!(bandit.arms[1].beta, 5.0);
        assert_eq!(bandit.arms[2].alpha, 6.0);
        assert_eq!(bandit.arms[2].beta, 7.0);
        Ok(())
    }).unwrap();
}

fn restore_failure_reaches_the_closure_and_runs_on_spec_defaults(error: DreamingPolicyLoadError) {
    let mut store = CountingStore {
        policy: Some(DreamingPolicy { min_attempts: 17, ..DreamingPolicy::default() }),
        policy_error: Some(error.clone()),
        ..Default::default()
    };
    let mut calls = 0;
    let result = run_with_dreaming_state(&mut store, |daemon, failure| {
        calls += 1;
        assert_eq!(failure, Some(&error));
        assert_eq!(daemon.policy.min_attempts, 3);
        Ok(42)
    });
    assert_eq!(calls, 1);
    assert_eq!(result, Ok(42));
    assert_eq!(store.writes, 1);
}

macro_rules! restore_failure_cases {
    ($($name:ident: $error:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            restore_failure_reaches_the_closure_and_runs_on_spec_defaults($error);
        })+
    };
}

restore_failure_cases! {
    coordinator_poisoned: DreamingPolicyLoadError::CoordinatorPoisoned,
    non_closed_glk_error: DreamingPolicyLoadError::Glk(GeniusLocusKitError::CounterExhausted),
}

#[test]
fn closed_estate_restore_error_ends_the_run_before_any_cycle() {
    let mut store = CountingStore {
        policy_error: Some(DreamingPolicyLoadError::Glk(GeniusLocusKitError::EstateNotOpen {
            estate_uuid: [7; 16],
        })),
        ..Default::default()
    };
    let mut calls = 0;
    let result = run_with_dreaming_state(&mut store, |_, _| {
        calls += 1;
        Ok(())
    });
    assert_eq!(result, Err(DreamRunError::EstateNotOpen {
        estate_uuid: [7; 16],
        step: "policy restore",
    }));
    assert_eq!(calls, 0);
    assert_eq!(store.loads.get(), 0);
    assert_eq!(store.writes, 0);
}

#[test]
fn absent_policy_builds_the_daemon_on_defaults() {
    let mut store = CountingStore::default();
    run_with_dreaming_state(&mut store, |daemon, failure| {
        assert_eq!(failure, None);
        assert_eq!(daemon.policy.min_attempts, 3);
        Ok(())
    }).unwrap();
}
