use neuron_kit::dreaming_cycle::{DreamingDaemonState, DreamingPolicy};
use neuron_kit::DreamingDaemon;

pub(crate) fn state(cycle_count: i64) -> DreamingDaemonState {
    let mut state = DreamingDaemon::new(DreamingPolicy::default()).daemon_state();
    state.last_timer_fire_epoch_secs = Some(1000.0);
    state.proposed_keys = vec!["a|b".to_string()];
    state.last_reindex_vocab = 3;
    state.cycle_count = cycle_count;
    state
}

