use super::*;

impl EstateCoordinator {
    pub fn force_mount_state(&mut self, handle: &EstateHandle, state: EstateMountState) {
        self.mount_states.insert(*handle, state);
    }
}
