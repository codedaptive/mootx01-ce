//! `impl V2ReclassifyFdcRequest`: decode.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use crate::v2::codec::{optional_bool, optional_integer, optional_string, optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::decode_helpers::optional_array;
use super::{V2FdcReclassifyMode, V2FdcScorerSelection, V2ReclassifyFdcRequest};

impl V2ReclassifyFdcRequest {
    /// Decode order: apply, mode, limit, then the selections, which only
    /// `scorer` accepts (the key present, even as an empty array, is refused for
    /// the other modes).
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let o = strict_object(value, ["estate_id", "apply", "mode", "limit", "selections"])?;
        let apply = optional_bool(o, "apply")?.unwrap_or(false);
        // Mode: case-insensitive and whitespace-tolerant ("ALL ", "SuspectOnly", etc.):
        // trimmed, then lowercased before comparing.
        // An unrecognised mode value is an invalid-argument refusal per data contract §2.
        // Canonical form is preserved in the enum value.
        let mode = match optional_string(o, "mode")?.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            None | Some("suspectonly") => V2FdcReclassifyMode::SuspectOnly,
            Some("all") => V2FdcReclassifyMode::All,
            Some("scorer") => V2FdcReclassifyMode::Scorer,
            Some(_) => return Err(V2InvalidArgument::new("$.mode",
                "mode must be \"suspectOnly\", \"all\", or \"scorer\".")),
        };
        // Limit: must be 1–50000 when present. Out-of-range is a refusal.
        let limit = match optional_integer(o, "limit")? {
            None => None,
            Some(raw) => {
                if raw < 1 || raw > 50_000 {
                    return Err(V2InvalidArgument::new("$.limit", "limit must be between 1 and 50000."));
                }
                Some(raw as usize)
            }
        };
        let raw_selections = optional_array(o, "selections")?;
        let mut selections = Vec::new();
        if mode == V2FdcReclassifyMode::Scorer {
            let values = raw_selections.unwrap_or_default();
            if values.len() > 25 {
                return Err(V2InvalidArgument::new("$.selections", "At most 25 selections are allowed."));
            }
            for value in &values {
                // Exactly the three keys, each a non-empty string.
                let field = |entry: &BTreeMap<String, JsonValue>, key: &str| entry.get(key)
                    .and_then(JsonValue::as_str).filter(|value| !value.is_empty()).map(str::to_owned);
                let selection = value.as_object()
                    .filter(|entry| entry.len() == 3)
                    .and_then(|entry| Some(V2FdcScorerSelection {
                        source_id: field(entry, "source_id")?,
                        result_id: field(entry, "result_id")?,
                        source_revision_digest: field(entry, "source_revision_digest")?,
                    }))
                    .ok_or_else(|| V2InvalidArgument::new("$.selections",
                        "Each selection needs source_id, result_id, and source_revision_digest."))?;
                selections.push(selection);
            }
            if apply && selections.is_empty() {
                return Err(V2InvalidArgument::new("$.selections", "Explicit selections are required to apply."));
            }
        } else if raw_selections.is_some() {
            return Err(V2InvalidArgument::new("$.selections", "Selections require mode=scorer."));
        }
        Ok(Self { estate_id: optional_uuid(o, "estate_id")?, apply, mode, limit, selections })
    }
}
