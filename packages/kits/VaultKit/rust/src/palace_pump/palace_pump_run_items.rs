use super::{CheckpointQueue, PalacePump, PalacePumpError, PalacePumpResult};
use crate::mcp_stdio_client::McpStdioClient;

impl PalacePump {
    /// Run the canonical four-noun pump: drift gate → enqueue the injected
    /// `Vec<PalaceItem>` stream → paced drain with per-noun round-trip verify.
    /// The caller supplies the items (the read seam); the pump owns the wire
    /// format and verification.
    pub fn run_items(
        &self,
        client: &mut McpStdioClient,
        queue: &mut CheckpointQueue,
        items: &[crate::palace_item::PalaceItem],
    ) -> Result<PalacePumpResult, PalacePumpError> {
        self.check_drift(client)?;
        self.enqueue_items(queue, items)?;
        let results = self.drain_items(queue, client)?;
        Ok(PalacePumpResult {
            items: results,
            withheld_secret_tier: 0,
        })
    }
}
