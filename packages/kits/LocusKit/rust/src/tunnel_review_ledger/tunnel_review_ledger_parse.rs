use super::{TunnelReviewEntry, TunnelReviewLedger};
use crate::error::LocusKitError;
use serde_json::Value;

impl TunnelReviewLedger {
    /// Empty ledger (fresh tunnel, no review activity).
    pub fn new() -> Self {
        Self::default()
    }

    // ─── Parse ──────────────────────────────

    /// Parse a tunnel's `ext` JSON into a ledger. `None` / blank input
    /// yields the empty ledger; corruption fails loud.
    pub fn parse(ext: Option<&str>) -> Result<Self, LocusKitError> {
        let text = match ext {
            Some(t) if !t.trim().is_empty() => t,
            _ => return Ok(Self::new()),
        };
        let root: Value = serde_json::from_str(text).map_err(|e| {
            LocusKitError::InvalidContent(format!(
                "tunnel ext is not valid JSON (fail-loud, not overwritten): {e}"
            ))
        })?;
        let Value::Object(map) = root else {
            return Err(LocusKitError::InvalidContent(
                "tunnel ext must be a JSON object".to_string(),
            ));
        };
        let mut ledger = Self::new();
        for (key, value) in map {
            match key.as_str() {
                "reviewedBy" => match value {
                    Value::String(s) => ledger.reviewed_by = Some(s),
                    _ => {
                        return Err(LocusKitError::InvalidContent(
                            "tunnel ext reviewedBy must be a string".to_string(),
                        ))
                    }
                },
                "endorsements" => ledger.endorsements = Self::entries(&value, "endorsements")?,
                "objections" => ledger.objections = Self::entries(&value, "objections")?,
                _ => ledger.unknown.push((key, value)),
            }
        }
        ledger.endorsements.sort_by(|a, b| a.by.cmp(&b.by));
        ledger.objections.sort_by(|a, b| a.by.cmp(&b.by));
        Ok(ledger)
    }

    fn entries(value: &Value, key: &str) -> Result<Vec<TunnelReviewEntry>, LocusKitError> {
        let Value::Array(items) = value else {
            return Err(LocusKitError::InvalidContent(format!(
                "tunnel ext {key} must be an array"
            )));
        };
        items
            .iter()
            .map(|item| {
                let Value::Object(fields) = item else {
                    return Err(LocusKitError::InvalidContent(format!(
                        "tunnel ext {key} entries must be objects"
                    )));
                };
                let mut by = None;
                let mut at = None;
                let mut tier = None;
                for (k, v) in fields {
                    match (k.as_str(), v) {
                        ("by", Value::String(s)) => by = Some(s.clone()),
                        ("at", Value::String(s)) => at = Some(s.clone()),
                        ("tier", Value::Number(n)) if n.is_i64() => tier = n.as_i64(),
                        _ => {
                            // A known-key entry with an unexpected field
                            // is corruption of ledger-owned data.
                            return Err(LocusKitError::InvalidContent(format!(
                                "tunnel ext {key} entry has unexpected field {k}"
                            )));
                        }
                    }
                }
                match (by, at, tier) {
                    (Some(by), Some(at_iso), Some(tier)) => {
                        Ok(TunnelReviewEntry { by, at_iso, tier })
                    }
                    _ => Err(LocusKitError::InvalidContent(format!(
                        "tunnel ext {key} entry missing by/at/tier"
                    ))),
                }
            })
            .collect()
    }
}
