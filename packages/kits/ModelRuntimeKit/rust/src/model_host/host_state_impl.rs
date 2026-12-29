use super::HostState;

impl HostState {
    /// Whether `package_id`'s backend load listed at `epoch` has been discarded.
    pub(super) fn is_discarded(&self, package_id: &str, epoch: u64) -> bool {
        self.backend_discards.get(package_id).is_some_and(|&mark| mark > epoch)
    }
}
