// dreaming_state_save_gate.rs
//
// Skips writing the dreaming daemon's state when it equals the last counted
// save. `DreamingPolicyStore::save_daemon_state` returns nothing and the
// manifest-backed store (`EstateManifestDreamingPolicyStore`) drops write
// errors, so a save counts only when `load_daemon_state` then returns exactly
// the state saved; an uncounted save is written again on the next call with
// that state.

mod dreaming_state_save_gate_impl;
mod dreaming_state_save_gate_load_seeded;

use crate::dreaming_cycle::DreamingDaemonState;
#[cfg(test)]
use crate::dreaming_cycle::DreamingPolicyStore;

/// Writes daemon state to a `DreamingPolicyStore` only when it changed since
/// the last counted save. Hold one gate across saves: the first save through a
/// fresh unseeded gate always writes.
#[derive(Debug)]
pub struct DreamingStateSaveGate {
    last_saved: Option<DreamingDaemonState>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dreaming_cycle::{DreamingDaemon, DreamingPolicy, DreamingPolicyLoadError};

    #[derive(Default)]
    struct RecordingStore {
        stored: Option<DreamingDaemonState>,
        saves: usize,
        drop_writes: bool,
    }

    impl DreamingPolicyStore for RecordingStore {
        fn try_load_policy(&self) -> Result<Option<DreamingPolicy>, DreamingPolicyLoadError> {
            Ok(None)
        }
        fn save_policy(&mut self, _policy: DreamingPolicy) {}
        fn load_daemon_state(&self) -> Option<DreamingDaemonState> {
            self.stored.clone()
        }
        fn save_daemon_state(&mut self, state: DreamingDaemonState) {
            self.saves += 1;
            if !self.drop_writes {
                self.stored = Some(state);
            }
        }
    }

    fn state(cycle_count: i64) -> DreamingDaemonState {
        let mut state = DreamingDaemon::new(DreamingPolicy::default()).daemon_state();
        state.last_timer_fire_epoch_secs = Some(1_000.0);
        state.proposed_keys = vec!["a|b".to_string()];
        state.last_reindex_vocab = 3;
        state.cycle_count = cycle_count;
        state
    }

    #[test]
    fn equal_state_saved_once() {
        let mut store = RecordingStore::default();
        let mut gate = DreamingStateSaveGate::seeded(None);
        assert!(gate.save_if_changed(&mut store, state(1)));
        assert!(!gate.save_if_changed(&mut store, state(1)));
        assert_eq!(store.saves, 1);
    }

    #[test]
    fn changed_state_is_written() {
        let mut store = RecordingStore::default();
        let mut gate = DreamingStateSaveGate::seeded(None);
        assert!(gate.save_if_changed(&mut store, state(1)));
        assert!(gate.save_if_changed(&mut store, state(2)));
        assert_eq!(store.saves, 2);
        assert_eq!(store.stored, Some(state(2)));
    }

    #[test]
    fn failed_save_does_not_count() {
        let mut store = RecordingStore {
            stored: Some(state(1)),
            drop_writes: true,
            ..RecordingStore::default()
        };
        let mut gate = DreamingStateSaveGate::seeded(Some(state(1)));
        assert!(gate.save_if_changed(&mut store, state(2)));
        assert!(gate.save_if_changed(&mut store, state(2)));
        assert_eq!(store.saves, 2);
    }

    #[test]
    fn load_seeded_returns_and_counts_the_stored_state() {
        // (row, stored, expected loaded, expected save_if_changed(state(1)), expected saves);
        // every row then expects the store to hold state(1)
        let rows = [
            ("stored state", Some(state(1)), Some(state(1)), false, 0),
            ("nothing stored", None, None, true, 1),
        ];
        for (row, stored, want_loaded, want_wrote, want_saves) in rows {
            let mut store = RecordingStore { stored, ..RecordingStore::default() };
            let (mut gate, loaded) = DreamingStateSaveGate::load_seeded(&store);
            assert_eq!(loaded, want_loaded, "row {row}: loaded state");
            let wrote = gate.save_if_changed(&mut store, state(1));
            assert_eq!(wrote, want_wrote, "row {row}: save_if_changed(state(1))");
            assert_eq!(store.saves, want_saves, "row {row}: store saves");
            assert_eq!(store.stored, Some(state(1)), "row {row}: stored state");
        }
    }
}
