use super::{TunnelReviewEntry, TunnelReviewLedger};
use serde_json::Value;

impl TunnelReviewLedger {
    // ─── Serialize (canonical) ──────────────

    /// Canonical serialization per the determinism contract. `None` when
    /// the ledger holds nothing (no owned content AND no unknown tenant
    /// keys) so an untouched tunnel keeps `ext` NULL.
    pub fn serialized(&self) -> Option<String> {
        let mut pairs: Vec<(String, Value)> = self.unknown.clone();
        if let Some(reviewed_by) = &self.reviewed_by {
            pairs.push(("reviewedBy".to_string(), Value::String(reviewed_by.clone())));
        }
        if !self.endorsements.is_empty() {
            pairs.push(("endorsements".to_string(), Self::entries_value(&self.endorsements)));
        }
        if !self.objections.is_empty() {
            pairs.push(("objections".to_string(), Self::entries_value(&self.objections)));
        }
        if pairs.is_empty() {
            return None;
        }
        let mut out = String::new();
        write_canonical_object(&pairs, &mut out);
        Some(out)
    }

    fn entries_value(entries: &[TunnelReviewEntry]) -> Value {
        Value::Array(
            entries
                .iter()
                .map(|e| {
                    serde_json::json!({
                        "at": e.at_iso,
                        "by": e.by,
                        "tier": e.tier,
                    })
                })
                .collect(),
        )
    }
}

// ─── Canonical JSON writer ──────────────────

/// Serialize a `serde_json::Value` canonically: compact, object keys
/// sorted byte-lexicographically at every level, serde_json-compatible
/// escaping. Hand-rolled instead of `serde_json::to_string` because
/// feature unification (GLK enables `preserve_order`) would otherwise
/// change map ordering under this crate. Non-integer numbers emit via
/// f64 Display (shortest repr). The ledger's own fields are strings and
/// integers only, so ledger-managed content is always byte-stable. Floats
/// inside unknown tenant keys are best-effort.
fn write_canonical(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                out.push_str(&i.to_string());
            } else if let Some(u) = n.as_u64() {
                out.push_str(&u.to_string());
            } else if let Some(f) = n.as_f64() {
                if f.fract() == 0.0 && f.abs() < 9.007_199_254_740_992e15 {
                    // Integral floats emit as "<n>.0" in both ports,
                    // keeping the float/int token distinction stable.
                    out.push_str(&format!("{}.0", f as i64));
                } else {
                    out.push_str(&format!("{f}"));
                }
            }
        }
        Value::String(s) => write_escaped(s, out),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            let mut pairs: Vec<(&String, &Value)> = map.iter().collect();
            pairs.sort_by(|a, b| a.0.cmp(b.0));
            out.push('{');
            for (i, (k, v)) in pairs.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_escaped(k, out);
                out.push(':');
                write_canonical(v, out);
            }
            out.push('}');
        }
    }
}

/// Top-level variant taking an explicit pair list (the ledger's unknown
/// keys plus owned keys) — sorted here, values recurse through
/// `write_canonical`.
fn write_canonical_object(pairs: &[(String, Value)], out: &mut String) {
    let mut sorted: Vec<&(String, Value)> = pairs.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    out.push('{');
    for (i, (k, v)) in sorted.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_escaped(k, out);
        out.push(':');
        write_canonical(v, out);
    }
    out.push('}');
}

/// serde_json-compatible string escaping.
fn write_escaped(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
