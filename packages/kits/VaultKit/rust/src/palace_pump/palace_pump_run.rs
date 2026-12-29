use super::{CheckpointQueue, PalacePump, PalacePumpError, PalacePumpResult};
use crate::drawer_mapping::DrawerMapping;
use crate::mcp_stdio_client::McpStdioClient;
use crate::vault_export_scope::VaultExportScope;

impl PalacePump {
    /// Run the whole pump for one estate: drift gate → project to `Vec<NoteIR>`
    /// → enqueue → paced drain with round-trip verification.
    ///
    /// Synchronous end to end, matching `DrawerMapping::export`.
    pub fn run(
        &self,
        client: &mut McpStdioClient,
        queue: &mut CheckpointQueue,
        coordinator: &genius_locus_kit::coordinator::EstateCoordinator,
        handle: &genius_locus_kit::handle::EstateHandle,
        scope: VaultExportScope,
        now_millis: i64,
    ) -> Result<PalacePumpResult, PalacePumpError> {
        // Refuse to write against a drifted surface.
        self.check_drift(client)?;

        let mapping = DrawerMapping::default();
        let projection = mapping
            .export(coordinator, handle, now_millis, scope)
            .map_err(|e| PalacePumpError::Mapping(e.to_string()))?;

        self.enqueue(queue, &projection.notes)?;
        let items = self.drain(queue, client)?;
        Ok(PalacePumpResult {
            items,
            withheld_secret_tier: projection.excluded_secret_tier,
        })
    }
}
