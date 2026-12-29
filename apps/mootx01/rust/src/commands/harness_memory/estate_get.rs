use super::*;

/// Fetch the full memory record for a single id via `moot_memory_get`.
///
/// The v2 `moot_memory_list` row carries only `memory_id/fetch/subject/provenance`
/// (additionalProperties:false). Location and content require this follow-up call,
/// which reads `placement.room` (original location string), `content`, and
/// `state` from the full structured record.
///
/// `Ok(None)` only when the daemon refuses with code `memory_not_found`, which
/// it answers for an unknown id and for a superseded one. Every other failure
/// (transport, malformed body, any other refusal) is returned as `Err`.
pub(super) fn estate_get(daemon: &dyn DaemonHttp, port: u16, memory_id: &str) -> Result<Option<EstateRecord>, DaemonCallError> {
    match call_tool(daemon, port, "moot_memory_get", json!({ "memory_id": memory_id })) {
        Ok(resp) => {
            // v2 envelope: result.structuredContent.data.memories[0]
            let item = resp
                .pointer("/result/structuredContent/data/memories/0")
                .ok_or_else(|| DaemonCallError::Transport("malformed moot_memory_get body: no memories[0]".to_string()))?;
            parse_estate_record(item)
                .map(Some)
                .ok_or_else(|| DaemonCallError::Transport(format!("malformed moot_memory_get record for {memory_id}")))
        }
        Err(DaemonCallError::Refused { code, .. }) if code == "memory_not_found" => Ok(None),
        Err(e) => Err(e),
    }
}
