use super::{CheckpointQueue, PalacePump, PalacePumpError, PalacePumpItemResult, PumpJobPayload};
use crate::mcp_stdio_client::McpStdioClient;
use crate::palace_response_parsing;

impl PalacePump {
    /// Drain the queue, writing each job to MemPalace and verifying it by
    /// `get_drawer` of the assigned id. Paces by `delay_per_item`. Each drained
    /// job is moved to `done/`, so a re-drain after a crash only re-processes
    /// jobs still in `pending/`.
    pub fn drain(
        &self,
        queue: &mut CheckpointQueue,
        client: &mut McpStdioClient,
    ) -> Result<Vec<PalacePumpItemResult>, PalacePumpError> {
        let mut results = Vec::new();
        for job_path in queue.pending_jobs()? {
            let payload = queue.read_job(&job_path)?;
            let result = self.process_job(&payload, client)?;
            results.push(result);
            queue.complete(&job_path)?;
            if !self.delay_per_item.is_zero() {
                std::thread::sleep(self.delay_per_item);
            }
        }
        Ok(results)
    }

    /// Write one job's drawer and verify it. The args were fully built at
    /// enqueue time, so this is pure transport + parse.
    fn process_job(
        &self,
        payload: &PumpJobPayload,
        client: &mut McpStdioClient,
    ) -> Result<PalacePumpItemResult, PalacePumpError> {
        // Write the drawer with the args built at enqueue time.
        let write_result = client.call_tool(
            "mempalace_add_drawer",
            serde_json::json!({
                "wing": payload.wing,
                "room": payload.room,
                "content": payload.content,
                "source_file": payload.source_file,
                "added_by": payload.added_by,
            }),
        )?;
        let drawer_id = match palace_response_parsing::parse_add_drawer_id(&write_result.text_blocks)
        {
            Ok(id) => id,
            Err(_) => {
                return Ok(PalacePumpItemResult {
                    source_key: payload.source_file.clone(),
                    drawer_id: None,
                    verified: false,
                })
            }
        };
        // Verify by round-trip fetch of the assigned id, not search.
        let verified = self.verify(client, &drawer_id, &payload.content);
        Ok(PalacePumpItemResult {
            source_key: payload.source_file.clone(),
            drawer_id: Some(drawer_id),
            verified,
        })
    }

    /// Fetch the drawer by id and confirm the written content came back
    /// verbatim. Any error or mismatch is a failed verification (recorded,
    /// never fatal).
    fn verify(&self, client: &mut McpStdioClient, drawer_id: &str, expected: &str) -> bool {
        match client.call_tool(
            "mempalace_get_drawer",
            serde_json::json!({ "drawer_id": drawer_id }),
        ) {
            Ok(fetch_result) => {
                match palace_response_parsing::parse_get_drawer(&fetch_result.text_blocks) {
                    Ok(fetched) => fetched.drawer_id == drawer_id && fetched.content == expected,
                    Err(_) => false,
                }
            }
            Err(_) => false,
        }
    }
}
