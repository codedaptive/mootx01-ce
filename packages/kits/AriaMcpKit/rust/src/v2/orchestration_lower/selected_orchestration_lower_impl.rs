//! The constructor of `SelectedOrchestrationLower` and its estate selection.
use genius_locus_kit::EstateHandle;
use uuid::Uuid;

use crate::estate_registry::EstateRegistry;
use crate::v2::orchestration::V2OrchestrationFailure;

use super::SelectedOrchestrationLower;

impl<'a> SelectedOrchestrationLower<'a> {
    pub fn new(registry: &'a EstateRegistry) -> Self {
        Self { registry }
    }

    pub(super) fn selected(&self, selected_estate_id: Uuid) -> Result<EstateHandle, V2OrchestrationFailure> {
        if selected_estate_id != self.registry.default.estate_id {
            return Err(V2OrchestrationFailure::EstateUnavailable);
        }
        Ok(self.registry.default.handle)
    }

    /// Bind federation sources to the estates already opened in this local
    /// registry. Source selection never inspects corpus content, and the
    /// selected requester is excluded so a self read cannot produce a
    /// federated receipt.
    pub(super) fn registered_peer_handles(&self, requester: EstateHandle) -> Vec<EstateHandle> {
        let requester_id = Uuid::from_bytes(requester.estate_uuid);
        let mut peers: Vec<_> = self
            .registry
            .extras
            .values()
            .filter(|estate| Uuid::from_bytes(estate.handle.estate_uuid) != requester_id)
            .map(|estate| estate.handle)
            .collect();
        peers.sort_by_key(|handle| Uuid::from_bytes(handle.estate_uuid).to_string());
        peers
    }
}
