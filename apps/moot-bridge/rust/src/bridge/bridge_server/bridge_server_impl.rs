// Stays whole past 150 lines: the private methods and response builders here serve several members, so splitting them out would widen visibility (small-files rule 3).
use crate::backend::BackendError;
use crate::bridge::{
    confirms_write, BridgeBackend, BridgeCallType, BridgeServer, FrameDisposition, SET_PRIMARY_TOOL, STATUS_TOOL,
};
use crate::stats::BridgeStats;
use serde_json::{json, Value};
use std::time::Instant;

impl BridgeServer {
    pub fn new(backends: Vec<BridgeBackend>, primary_index: usize) -> BridgeServer {
        assert_eq!(backends.len(), 2, "bridge requires exactly two backends");
        assert!(primary_index < 2, "primary_index must be 0 or 1");
        BridgeServer {
            backends,
            primary_index,
            stats: BridgeStats::new(),
            next_secondary_id: 1,
            pending_diagnostics: Vec::new(),
        }
    }

    fn primary_idx(&self) -> usize {
        self.primary_index
    }
    fn secondary_idx(&self) -> usize {
        1 - self.primary_index
    }

    pub fn primary_name(&self) -> &str {
        &self.backends[self.primary_idx()].name
    }
    pub fn secondary_name(&self) -> &str {
        &self.backends[self.secondary_idx()].name
    }

    /// Consumes the server and returns the final stats snapshot (for the shutdown
    /// report) plus the backends so the caller can stop them.
    pub fn into_parts(self) -> (crate::stats::BridgeStatsSnapshot, Vec<BridgeBackend>) {
        (self.stats.snapshot(), self.backends)
    }

    /// Borrows the live stats. `handle_status` snapshots them for the status tool, and the
    /// shutdown report takes its final snapshot through `into_parts`. Only the test suites
    /// call this accessor.
    pub fn stats(&self) -> &BridgeStats {
        &self.stats
    }

    /// Returns the diagnostic lines raised since the last call and clears them. The
    /// run loop writes them to its diagnostics stream after each message.
    pub fn take_diagnostics(&mut self) -> Vec<String> {
        std::mem::take(&mut self.pending_diagnostics)
    }

    // MARK: - Per-message handling

    /// Handles one client message end to end, collecting its response without a
    /// trailing newline (None for a notification). Any mirror exchange finishes
    /// before this returns; collecting a reply cannot fail.
    pub fn handle_message(&mut self, line: &str) -> Option<String> {
        let mut response = None;
        let result: Result<(), std::convert::Infallible> = self.handle_message_then(line, |reply| {
            response = Some(reply.to_string());
            Ok(())
        });
        match result {
            Ok(()) => response,
            Err(never) => match never {},
        }
    }

    /// Handles one message, delivering its reply at most once, without a newline.
    /// Notifications have no reply. For a WRITE with a primary reply, the callback
    /// runs before translation and mirroring; callback failure prevents mirroring.
    /// A primary transport error also skips mirroring. Any mirror attempt finishes
    /// before this returns.
    ///
    /// The three-way split is the whole point: reject / notify / request. A frame
    /// the bridge cannot read is answered here and forwarded nowhere, so a
    /// backend never has to reply to garbage the bridge would then fail to read
    /// back off its stdout.
    pub(crate) fn handle_message_then<E>(
        &mut self,
        line: &str,
        deliver: impl FnOnce(&str) -> Result<(), E>,
    ) -> Result<(), E> {
        let (parsed, method, id_value) = match Self::classify_frame(line) {
            // Rejected at the boundary: the client gets a JSON-RPC error and NO
            // backend sees the line. Draining a backend's stdout after the fact
            // would race legitimate traffic and would still have let the
            // malformed frame through, so the refusal happens before any write.
            FrameDisposition::Reject { code, message } => {
                return deliver(&Self::protocol_error_line(code, &message));
            }
            // A real notification: valid envelope, no id, so no response is owed.
            // Forward to BOTH backends so a backend that relies on, e.g.,
            // `notifications/initialized` stays in sync. Hoist the indices into
            // locals first — indexing mutably while a method call borrows `self`
            // would otherwise conflict under the borrow checker.
            // A refused send is reported once as a diagnostic line and the run goes on:
            // a notification has no response, so there is no client reply to carry
            // the failure, and the other backend still gets its copy.
            FrameDisposition::Notification => {
                for idx in [self.primary_idx(), self.secondary_idx()] {
                    let result = self.backends[idx].transport.send_notification(line);
                    if let Err(e) = result {
                        let name = &self.backends[idx].name;
                        self.pending_diagnostics.push(format!(
                            "[bridge] notification to {name} failed: {e}"
                        ));
                    }
                }
                return Ok(());
            }
            FrameDisposition::Request { parsed, method, id } => (parsed, method, id),
        };

        let response = match method.as_str() {
            "tools/list" => self.handle_tools_list(line, &id_value),
            "tools/call" => {
                let tool_name = parsed
                    .get("params")
                    .and_then(|p| p.get("name"))
                    .and_then(|n| n.as_str())
                    .unwrap_or("")
                    .to_string();
                if tool_name == SET_PRIMARY_TOOL {
                    self.handle_set_primary(&parsed, id_value)
                } else if tool_name == STATUS_TOOL {
                    self.handle_status(id_value)
                } else {
                    return self.handle_tool_call(line, &parsed, &tool_name, &id_value, deliver);
                }
            }
            // initialize and any other id-bearing method: forward to primary.
            _ => self.forward_to_primary(line, &method, &id_value),
        };
        deliver(&response)
    }

    /// Forwards tools/list to the primary, splices the two bridge-owned tools into
    /// the returned tool array, and returns the relayed line. On any shape
    /// surprise it relays the primary's response verbatim.
    fn handle_tools_list(&mut self, line: &str, id: &Value) -> String {
        let pi = self.primary_idx();
        let start = Instant::now();
        let response = match self.backends[pi].transport.send_and_receive(line) {
            Ok(r) => r,
            Err(e) => return Self::transport_error_line(&e, id),
        };
        let label = format!("{}.tools/list", self.backends[pi].name);
        self.stats.record_latency(start.elapsed().as_secs_f64(), &label);

        let mut root: Value = match serde_json::from_str(&response) {
            Ok(v) => v,
            Err(_) => return response,
        };
        let spliced = root
            .get_mut("result")
            .and_then(|r| r.get_mut("tools"))
            .and_then(|t| t.as_array_mut())
            .map(|tools| {
                tools.push(Self::bridge_set_primary_schema());
                tools.push(Self::bridge_status_schema());
            });
        if spliced.is_none() {
            return response;
        }
        serde_json::to_string(&root).unwrap_or(response)
    }

    /// Forwards a backend tools/call to the primary. On a transport error, delivers
    /// a bridge error and returns; otherwise delivers the reply before classification.
    /// Only WRITE calls with successful delivery are then translated and mirrored.
    fn handle_tool_call<E>(
        &mut self,
        line: &str,
        parsed: &Value,
        tool_name: &str,
        id: &Value,
        deliver: impl FnOnce(&str) -> Result<(), E>,
    ) -> Result<(), E> {
        let pi = self.primary_idx();
        let start = Instant::now();
        let response = match self.backends[pi].transport.send_and_receive(line) {
            Ok(r) => r,
            Err(e) => return deliver(&Self::transport_error_line(&e, id)),
        };
        let label = format!("{}.tools/call", self.backends[pi].name);
        self.stats.record_latency(start.elapsed().as_secs_f64(), &label);
        deliver(&response)?;

        // Classify against the PRIMARY's verbMap (the backend the client drives).
        // Only WRITE calls fan out. A read is served from the primary alone.
        if Self::classify_call(tool_name, &self.backends[pi].verb_map) == Some(BridgeCallType::Write) {
            self.mirror_write(parsed);
        }
        Ok(())
    }

    /// Translates and awaits one mirror exchange, counting failures without
    /// changing the primary reply that has already been delivered.
    fn mirror_write(&mut self, parsed: &Value) {
        let pi = self.primary_idx();
        let fresh_id = self.next_secondary_id;
        self.next_secondary_id += 1;
        let si = self.secondary_idx();
        let translated = Self::translate_call(
            Some(parsed),
            BridgeCallType::Write,
            &self.backends[pi].verb_map,
            &self.backends[si].verb_map,
            fresh_id,
        );
        match translated {
            None => {
                // Could not extract the content to mirror — count as a failure so
                // stats stay honest, but never surface it.
                self.stats.record_secondary_failure();
            }
            Some(translated_line) => {
                let mirror_start = Instant::now();
                match self.backends[si].transport.send_and_receive(&translated_line) {
                    // A backend that answered with a JSON-RPC error or an
                    // `isError` tool result did NOT store the write. Count it as
                    // a secondary failure, not as a completed mirror, so the
                    // stats never report a data gap as success.
                    Ok(response) if Self::is_failed_tool_response(&response) => {
                        self.stats.record_secondary_failure()
                    }
                    // B-6 write confirmation (SPEC § 5 B-6), run after the checks above. The
                    // reply must prove the write was stored, read by the secondary's own
                    // `resultFormat`. A reply that fails it is a mirror failure: counted,
                    // and no mirror latency recorded. The client's reply is unchanged.
                    Ok(reply) => {
                        let format = &self.backends[si].verb_map.result_format;
                        // `is_failed_tool_response` has already rejected unparseable
                        // replies, so this parse succeeds; the fallback counts as a failure.
                        let confirmed = serde_json::from_str::<Value>(&reply)
                            .map(|parsed| confirms_write(&parsed, format))
                            .unwrap_or(false);
                        if confirmed {
                            let mlabel = format!("{}.tools/call.mirror", self.backends[si].name);
                            self.stats
                                .record_latency(mirror_start.elapsed().as_secs_f64(), &mlabel);
                        } else {
                            self.stats.record_secondary_failure();
                        }
                    }
                    Err(_) => self.stats.record_secondary_failure(),
                }
            }
        }
    }

    /// Forwards an arbitrary id-bearing method (e.g. initialize) to the primary.
    fn forward_to_primary(&mut self, line: &str, method: &str, id: &Value) -> String {
        let pi = self.primary_idx();
        let start = Instant::now();
        let response = match self.backends[pi].transport.send_and_receive(line) {
            Ok(r) => r,
            Err(e) => return Self::transport_error_line(&e, id),
        };
        let label = format!("{}.{}", self.backends[pi].name, method);
        self.stats.record_latency(start.elapsed().as_secs_f64(), &label);
        response
    }

    // MARK: - Bridge-owned tools

    /// bridge_set_primary { backend }: flip which backend is primary, effective
    /// immediately, and confirm. Unknown backend → tool-result error.
    fn handle_set_primary(&mut self, parsed: &Value, id: Value) -> String {
        let requested = parsed
            .get("params")
            .and_then(|p| p.get("arguments"))
            .and_then(|a| a.get("backend"))
            .and_then(|b| b.as_str());
        let requested = match requested {
            Some(r) => r.to_string(),
            None => {
                return Self::tool_error_line(
                    &id,
                    "bridge_set_primary requires a `backend` string argument",
                )
            }
        };
        let new_index = self.backends.iter().position(|b| b.name == requested);
        match new_index {
            None => {
                let names: Vec<&str> = self.backends.iter().map(|b| b.name.as_str()).collect();
                Self::tool_error_line(
                    &id,
                    &format!(
                        "bridge_set_primary: unknown backend \"{}\" — configured backends are: {}",
                        requested,
                        names.join(", ")
                    ),
                )
            }
            Some(idx) => {
                let previous = self.backends[self.primary_idx()].name.clone();
                self.primary_index = idx;
                let confirmation = format!(
                    "primary is now \"{requested}\" (was \"{previous}\"); reads and returned \
                     responses now come from \"{requested}\", writes still fan out to both"
                );
                Self::tool_text_line(&id, &confirmation)
            }
        }
    }

    /// bridge_status: report current primary/secondary, a latency summary per series and the
    /// total count of secondary write failures.
    fn handle_status(&self, id: Value) -> String {
        let snap = self.stats.snapshot();
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!("primary:   {}", self.primary_name()));
        lines.push(format!("secondary: {}", self.secondary_name()));
        let names: Vec<&str> = self.backends.iter().map(|b| b.name.as_str()).collect();
        lines.push(format!("backends:  {}", names.join(", ")));
        if snap.series.is_empty() {
            lines.push("stats:     (no traffic yet)".to_string());
        } else {
            lines.push("stats:".to_string());
            for s in &snap.series {
                lines.push(format!(
                    "  {}: mean {:.2} ms  p95 {:.2} ms  n={}",
                    s.label,
                    s.mean * 1000.0,
                    s.p95 * 1000.0,
                    s.total_count
                ));
            }
        }
        lines.push(format!(
            "secondary write failures (non-fatal): {}",
            snap.secondary_failure_count
        ));
        Self::tool_text_line(&id, &lines.join("\n"))
    }

    // MARK: - Response builders

    fn tool_text_line(id: &Value, text: &str) -> String {
        let envelope = json!({
            "jsonrpc": "2.0", "id": id,
            "result": { "content": [ { "type": "text", "text": text } ], "isError": false }
        });
        serde_json::to_string(&envelope).unwrap_or_default()
    }

    fn tool_error_line(id: &Value, message: &str) -> String {
        let envelope = json!({
            "jsonrpc": "2.0", "id": id,
            "result": { "content": [ { "type": "text", "text": message } ], "isError": true }
        });
        serde_json::to_string(&envelope).unwrap_or_default()
    }

    /// A primary-path failure. An oversized reply has been drained and gets an
    /// internal error with the request id. Other failures keep the null-id -32000
    /// transport response and its diagnostic prefix.
    fn transport_error_line(error: &BackendError, id: &Value) -> String {
        let envelope = match error {
            BackendError::ReplyTooLarge { .. } => json!({
                "jsonrpc": "2.0", "id": id,
                "error": { "code": -32603, "message": error.to_string() }
            }),
            BackendError::Message(message) => json!({
                "jsonrpc": "2.0", "id": Value::Null,
                "error": { "code": -32000, "message": format!("bridge: primary backend error: {message}") }
            }),
        };
        serde_json::to_string(&envelope).unwrap_or_default()
    }
}
