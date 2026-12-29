// row_attribute_view/project_attributes.rs
//
// `project_attributes`: one row group's latest writes as `(field, value)` pairs.

use std::collections::HashMap;

use super::{RowAuditEntry, RowAuditValue};


/// Select the latest-HLC entry per field_path within one row group,
/// then extract attributes.
pub(super) fn project_attributes(entries: &[&RowAuditEntry], vocab: &[String]) -> Vec<(u8, u8)> {
    // Latest-HLC dedup per field_path within this row.
    let mut latest: HashMap<&str, &RowAuditEntry> = HashMap::new();
    for entry in entries {
        let path = entry.field_path.as_str();
        match latest.get(path) {
            Some(existing) if existing.hlc >= entry.hlc => {
                // existing is at least as recent; keep it
            }
            _ => {
                latest.insert(path, entry);
            }
        }
    }

    let mut attrs: Vec<(u8, u8)> = Vec::new();

    for (field_path, entry) in &latest {
        // Find the vocabulary index for this field_path.
        let Some(idx) = vocab.iter().position(|s| s == field_path) else {
            continue;
        };
        let field = idx as u8;
        match entry.value {
            RowAuditValue::Bitmap(v) => {
                // Each set bit at position p → attribute (field, p).
                let mut remaining = v;
                while remaining != 0 {
                    let p = remaining.trailing_zeros() as u8;
                    attrs.push((field, p));
                    remaining &= remaining - 1;
                }
            }
            RowAuditValue::Integer(n) => {
                // Low byte flows through as the attribute value.
                attrs.push((field, (n & 0xFF) as u8));
            }
            RowAuditValue::Null => {
                // No attribute produced.
            }
        }
    }

    // Sort ascending by (field, value) for deterministic output.
    attrs.sort_unstable();
    attrs
}

