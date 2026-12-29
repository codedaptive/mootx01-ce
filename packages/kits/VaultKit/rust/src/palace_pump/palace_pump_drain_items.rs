use super::{CheckpointQueue, PalaceItemJobPayload, PalacePump, PalacePumpError, PalacePumpItemResult};
use crate::mcp_stdio_client::McpStdioClient;
use crate::palace_pump_mapping;
use crate::palace_response_parsing;

impl PalacePump {
    /// Drain the four-noun queue, writing each job's call to MemPalace and
    /// verifying it by the noun's read tool. Each drained job is moved to
    /// `done/`, so a re-drain after a crash only re-processes pending jobs.
    pub fn drain_items(
        &self,
        queue: &mut CheckpointQueue,
        client: &mut McpStdioClient,
    ) -> Result<Vec<PalacePumpItemResult>, PalacePumpError> {
        let mut results = Vec::new();
        for job_path in queue.pending_jobs()? {
            let payload = queue.read_item_job(&job_path)?;
            let result = self.process_item_job(&payload, client)?;
            results.push(result);
            queue.complete(&job_path)?;
            if !self.delay_per_item.is_zero() {
                std::thread::sleep(self.delay_per_item);
            }
        }
        Ok(results)
    }

    /// Write one four-noun job's call and verify it by the noun's read tool.
    ///
    /// Security: the tool name is re-validated against the write-tool allowlist
    /// before every invocation. A persisted payload whose `call.tool` names any
    /// tool outside the four canonical write tools is rejected — never forwarded
    /// to the MCP server — so a tampered queue job cannot invoke arbitrary
    /// MemPalace tools during drain.
    fn process_item_job(
        &self,
        payload: &PalaceItemJobPayload,
        client: &mut McpStdioClient,
    ) -> Result<PalacePumpItemResult, PalacePumpError> {
        // Allowlist check: only the four write tools are permitted. The name
        // was embedded in the payload at enqueue time; validate before draining
        // to guard against tampered queue files on disk.
        const ALLOWED_WRITE_TOOLS: &[&str] = &[
            palace_pump_mapping::ADD_DRAWER_TOOL,
            palace_pump_mapping::CREATE_TUNNEL_TOOL,
            palace_pump_mapping::KG_ADD_TOOL,
            palace_pump_mapping::DIARY_WRITE_TOOL,
        ];
        if !ALLOWED_WRITE_TOOLS.contains(&payload.call.tool.as_str()) {
            // Log to stderr and count as a failed item, not a hard error, so the
            // drain continues.
            eprintln!(
                "vault-pump: refusing persisted tool '{}' for '{}' — not in write allowlist",
                payload.call.tool, payload.source_id
            );
            return Ok(PalacePumpItemResult {
                source_key: payload.source_id.clone(),
                drawer_id: None,
                verified: false,
            });
        }

        let args = serde_json::Value::Object(
            payload.call.arguments.clone().into_iter().collect(),
        );
        let write_result = match client.call_tool(&payload.call.tool, args) {
            Ok(r) => r,
            Err(_) => {
                return Ok(PalacePumpItemResult {
                    source_key: payload.source_id.clone(),
                    drawer_id: None,
                    verified: false,
                })
            }
        };
        let id_key = palace_response_parsing::assigned_id_key(payload.noun);
        let assigned_id =
            match palace_response_parsing::parse_assigned_id(&write_result.text_blocks, id_key) {
                Some(id) => id,
                None => {
                    return Ok(PalacePumpItemResult {
                        source_key: payload.source_id.clone(),
                        drawer_id: None,
                        verified: false,
                    })
                }
            };
        let verified = self.verify_item(client, payload, &assigned_id);
        Ok(PalacePumpItemResult {
            source_key: payload.source_id.clone(),
            drawer_id: Some(assigned_id),
            verified,
        })
    }
}
