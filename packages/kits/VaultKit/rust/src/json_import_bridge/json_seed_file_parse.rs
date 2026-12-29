use std::collections::BTreeSet;

use crate::error::VaultKitError;

use super::err::err;
use super::json_value_helpers::{int_value, optional_array};
use super::parse_fact::parse_fact;
use super::parse_record::parse_record;
use super::parse_tunnel::parse_tunnel;
use super::{
    JsonImportLimits, JsonSeedFact, JsonSeedFile, JsonSeedRecord, JsonSeedTunnel,
    SUPPORTED_FORMAT_VERSION,
};

// Closed key vocabulary (rigid schema: unknown keys are hard errors,
// because a misspelled optional key silently changing an estate is exactly
// the partial-damage class this lane exists to eliminate).
const TOP_LEVEL_KEYS: [&str; 5] = ["format_version", "name", "records", "facts", "tunnels"];

impl JsonSeedFile {
    /// Parse and validate a whole seed file BEFORE any estate work.
    ///
    /// Any violation returns `VaultKitError::SeedFileInvalid` with ONE message
    /// naming the first offending element (record index + id where
    /// applicable). Messages are pinned byte-identical across ports.
    /// `now_ms` is the import instant supplied by the caller (deterministic
    /// clock discipline) — it anchors the capture_date future-skew gate.
    pub fn parse(data: &[u8], limits: &JsonImportLimits, now_ms: i64) -> Result<JsonSeedFile, VaultKitError> {
        // Byte ceiling on the in-memory document. `import_seed` additionally
        // charges the on-disk size before reading (palace pattern); this
        // check keeps the parser safe for callers that hand it raw bytes.
        if data.len() > limits.max_seed_file_bytes {
            return Err(err(format!(
                "seed file exceeds byte ceiling: {} bytes > limit {}",
                data.len(),
                limits.max_seed_file_bytes
            )));
        }

        // Phase 1 — parse. Library error detail is deliberately NOT
        // included: parser libraries phrase failures differently, and the
        // determinism script compares error output across ports.
        let parsed: serde_json::Value = match serde_json::from_slice(data) {
            Ok(v) => v,
            Err(_) => return Err(err("seed file is malformed JSON".to_string())),
        };
        let root = match parsed.as_object() {
            Some(o) => o,
            None => return Err(err("seed file top level must be a JSON object".to_string())),
        };

        // Rigid schema: unknown top-level keys are hard errors. serde_json's
        // default map is a BTreeMap (sorted keys), so the first unknown key
        // is alphabetically first.
        if let Some(unknown) = root.keys().find(|k| !TOP_LEVEL_KEYS.contains(&k.as_str())) {
            return Err(err(format!(
                "unknown top-level key \"{unknown}\" — schema v1 keys are format_version, name, records, facts, tunnels"
            )));
        }

        // format_version gate runs FIRST among field checks: a future-
        // version file must fail on the version, not on whatever field
        // changed.
        let version_value = root
            .get("format_version")
            .ok_or_else(|| err("format_version is missing (expected 1)".to_string()))?;
        let version = int_value(version_value)
            .ok_or_else(|| err("format_version must be an integer (expected 1)".to_string()))?;
        if version != SUPPORTED_FORMAT_VERSION {
            return Err(err(format!(
                "unsupported format_version: found {version}, expected 1"
            )));
        }

        let name = match root.get("name").and_then(|v| v.as_str()) {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => return Err(err("name is missing or empty".to_string())),
        };

        let records_raw = match root.get("records").and_then(|v| v.as_array()) {
            Some(a) => a,
            None => return Err(err("records is missing (expected an array)".to_string())),
        };
        let facts_raw = optional_array(root, "facts")?;
        let tunnels_raw = optional_array(root, "tunnels")?;

        // Row ceiling — ONE total across all three sections.
        let total_rows = records_raw.len() + facts_raw.len() + tunnels_raw.len();
        if total_rows > limits.max_rows {
            return Err(err(format!(
                "seed file exceeds row ceiling: {} elements > limit {}",
                total_rows, limits.max_rows
            )));
        }

        // Phase 2 — total validation, in file order, first offender wins.
        let mut records: Vec<JsonSeedRecord> = Vec::with_capacity(records_raw.len());
        let mut seen_ids: BTreeSet<String> = BTreeSet::new();
        for (index, element) in records_raw.iter().enumerate() {
            records.push(parse_record(element, index, &mut seen_ids, now_ms)?);
        }
        let record_ids = seen_ids;

        let mut facts: Vec<JsonSeedFact> = Vec::with_capacity(facts_raw.len());
        for (index, element) in facts_raw.iter().enumerate() {
            facts.push(parse_fact(element, index, &record_ids)?);
        }

        let mut tunnels: Vec<JsonSeedTunnel> = Vec::with_capacity(tunnels_raw.len());
        for (index, element) in tunnels_raw.iter().enumerate() {
            tunnels.push(parse_tunnel(element, index, &record_ids)?);
        }

        Ok(JsonSeedFile {
            format_version: version,
            name,
            records,
            facts,
            tunnels,
        })
    }
}
