use super::*;

/// Dedup index persisted at ~/.mootx01/codex-memory/chronicle-index.json.
#[derive(Default, Serialize, Deserialize)]
pub(super) struct ChronicleIndex {
    pub(super) hashes: std::collections::HashMap<String, String>,
}
