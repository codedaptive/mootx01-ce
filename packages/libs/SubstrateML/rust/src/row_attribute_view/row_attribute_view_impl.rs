// row_attribute_view/row_attribute_view_impl.rs
//
// Inherent impl of `RowAttributeView`: the direct constructor and the
// audit-entry factory `from`.

use std::collections::HashMap;

use super::build_vocab::build_vocab;
use super::project_attributes::project_attributes;
use super::uuid_string::uuid_string;
use super::{RowAttributeView, RowAuditEntry};

impl RowAttributeView {
    /// Direct constructor — available for tests and for downstream
    /// engines that supply their own views. Sorts attributes ascending
    /// by (field, value) to match factory output ordering.
    pub fn new(row_id: u128, tier: impl Into<String>, attributes: Vec<(u8, u8)>) -> Self {
        let mut attrs = attributes;
        attrs.sort_unstable();
        Self {
            row_id,
            tier: tier.into(),
            attributes: attrs,
        }
    }

    /// Build a `RowAttributeView` array from a flat list of `RowAuditEntry` values.
    ///
    /// Algorithm:
    ///
    /// 1. Build a shared vocabulary of all distinct `field_path` strings,
    ///    sorted alphabetically and capped at 64 (the 6-bit field-index
    ///    limit of `Item`).
    ///
    /// 2. Group entries by `(tier, row_id)`.
    ///
    /// 3. Within each group, take the LATEST entry per `field_path`
    ///    (HLC ordering ascending — last write wins, matching the
    ///    AuditLogFold projection rule).
    ///
    /// 4. Extract attributes from each surviving entry's `value`
    ///    using the rules in the file header. Rows that produce
    ///    zero attributes are dropped.
    ///
    /// The returned array is sorted by `(tier, row_id)` as a string pair
    /// for deterministic output.
    pub fn from(audit_entries: &[RowAuditEntry]) -> Vec<RowAttributeView> {
        if audit_entries.is_empty() {
            return Vec::new();
        }

        // Step 1 — build shared field_path vocabulary (max 64 entries).
        let vocab = build_vocab(audit_entries);

        // Step 2 — group by (tier, row_id).
        let mut groups: HashMap<(String, u128), Vec<&RowAuditEntry>> = HashMap::new();
        for entry in audit_entries {
            groups
                .entry((entry.tier.clone(), entry.row_id))
                .or_default()
                .push(entry);
        }

        // Steps 3+4 — project each group to a RowAttributeView.
        let mut views: Vec<RowAttributeView> = Vec::with_capacity(groups.len());

        for ((tier, row_id), entries) in groups {
            let attrs = project_attributes(&entries, &vocab);
            if attrs.is_empty() {
                continue;
            }
            views.push(RowAttributeView {
                row_id,
                tier,
                attributes: attrs,
            });
        }

        // Deterministic output order: (tier, row_id formatted as hyphenated UUID string).
        // row_id is a u128 representing a UUID; formatted as "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
        // for lexicographic ordering.
        views.sort_by(|a, b| {
            let t = a.tier.cmp(&b.tier);
            if t != std::cmp::Ordering::Equal {
                return t;
            }
            // UUID string sort: format both as hyphenated UUID strings for
            // lexicographic ordering.
            uuid_string(a.row_id).cmp(&uuid_string(b.row_id))
        });

        views
    }
}
