use super::*;

impl EstateCoordinator {
    pub fn hold_room_rollup_burst(&self, handle: &EstateHandle) -> bool {
        let Some(watch) = self.room_rollup_watches.borrow().get(handle).cloned() else {
            return false;
        };
        watch.pending.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get_or_insert_with(HashMap::new);
        true
    }
}
