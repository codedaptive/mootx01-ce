use super::*;

/// Maximum `memory_ids` per `moot_memory_get` call (server limit).
const ESTATE_GET_BATCH_SIZE: usize = 50;

/// Fetch full records for many ids via `moot_memory_get` with `memory_ids`.
///
/// Sends `ceil(n / 50)` calls of at most `ESTATE_GET_BATCH_SIZE` ids. Every
/// element of `data.memories` is parsed with `parse_estate_record`. A refusal
/// is returned. A chunk that answers fewer records than it was asked for is
/// returned as `Refused { code: "memory_not_found" }` naming the missing ids:
/// no record is ever dropped silently. Order follows the server's order within
/// each chunk.
pub(super) fn estate_get_batch(daemon: &dyn DaemonHttp, port: u16, ids: &[String]) -> Result<Vec<EstateRecord>, DaemonCallError> {
    let mut records = Vec::new();
    for chunk in ids.chunks(ESTATE_GET_BATCH_SIZE) {
        let resp = call_tool(daemon, port, "moot_memory_get", json!({ "memory_ids": chunk }))?;
        let arr = resp
            .pointer("/result/structuredContent/data/memories")
            .and_then(|v| v.as_array())
            .ok_or_else(|| DaemonCallError::Transport("malformed moot_memory_get batch: no memories array".to_string()))?;
        let parsed: Vec<EstateRecord> = arr.iter().filter_map(parse_estate_record).collect();
        if parsed.len() < chunk.len() {
            let got: std::collections::HashSet<&str> = parsed.iter().map(|r| r.id.as_str()).collect();
            let missing: Vec<&str> = chunk.iter().map(String::as_str).filter(|id| !got.contains(id)).collect();
            return Err(DaemonCallError::Refused {
                code: "memory_not_found".to_string(),
                message: format!(
                    "batch answered {} of {} records; missing: {}",
                    parsed.len(),
                    chunk.len(),
                    missing.join(", ")
                ),
            });
        }
        records.extend(parsed);
    }
    Ok(records)
}
