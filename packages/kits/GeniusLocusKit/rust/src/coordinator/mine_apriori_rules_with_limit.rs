//! `EstateCoordinator::mine_apriori_rules_with_limit`: Internal entry point for
//! `mine_apriori_rules` that accepts an explicit entry limit.

use super::*;

impl EstateCoordinator {
    /// Internal entry point for `mine_apriori_rules` that accepts an explicit
    /// entry limit. The public surface always passes `MAX_APRIORI_AUDIT_ENTRIES`;
    /// this variant exists so tests can exercise the cap at a small scale
    /// without injecting 50,000 entries.
    pub(crate) fn mine_apriori_rules_with_limit(
        &self,
        handle: &EstateHandle,
        thresholds: substrate_ml::apriori_mining::AprioriThresholds,
        entry_limit: usize,
    ) -> Result<Vec<substrate_ml::apriori_mining::AprioriRule>, VerbDispatchError> {
        use crate::audit::UnifiedAuditValue;
        use substrate_ml::row_attribute_view::{RowAuditEntry, RowAuditValue, RowAttributeView};

        let estate = self.estate_for_verb(handle)?;

        // Replay the estate's LocusKit audit trail into a UnifiedAuditLog.
        // Uses the same read-only path as `verify_audit_chain`.
        let log = crate::hydration::feed_audit_log_from_estate(estate)
            .map_err(|e| VerbDispatchError::from(remap("mineAprioriRules", "", e)))?;

        let all_ordered = log.ordered_entries();

        if all_ordered.is_empty() {
            return Ok(vec![]);
        }

        // Bound the materialization to the most-recent `entry_limit` entries
        // (HLC-ascending tail). Prevents a caller-induced OOM/hang on estates
        // with a large lifetime audit history. Entries beyond the cap are
        // oldest-first; dropping them means the oldest events are excluded,
        // which is the correct behavior for a recency-biased analysis window.
        let ordered: &[_] = if all_ordered.len() > entry_limit {
            &all_ordered[all_ordered.len() - entry_limit..]
        } else {
            &all_ordered
        };

        // Convert each UnifiedAuditEntry to RowAuditEntry using the value
        // mapping documented on `mine_apriori_rules`.
        // String and Bytes values have no canonical 6-bit Item encoding and
        // are mapped to Null so RowAttributeView drops them.
        let audit_entries: Vec<RowAuditEntry> = ordered
            .iter()
            .map(|entry| {
                // row_id.0 is a [u8; 16] UUID byte sequence; interpret as u128
                // big-endian to match UUID canonical order (network byte order).
                let row_id = u128::from_be_bytes(entry.row_id.0);

                let value = match &entry.after_value {
                    UnifiedAuditValue::Null => RowAuditValue::Null,
                    UnifiedAuditValue::Bitmap(v) => RowAuditValue::Bitmap(*v),
                    UnifiedAuditValue::Integer(n) => RowAuditValue::Integer(*n),
                    // String and Bytes have no canonical 6-bit Item encoding;
                    // map to Null so RowAttributeView drops the entry.
                    UnifiedAuditValue::StringValue(_) | UnifiedAuditValue::Bytes(_) => {
                        RowAuditValue::Null
                    }
                };

                RowAuditEntry::new(
                    row_id,
                    entry.tier.raw_value(),
                    &entry.field_path,
                    entry.hlc,
                    value,
                )
            })
            .collect();

        // Build RowAttributeView rows (last-HLC-wins per (tier, row, field))
        // and run the Apriori engine.
        let views = RowAttributeView::from(&audit_entries);
        let rows: Vec<Vec<substrate_ml::association_rule_mining::Item>> = views
            .iter()
            .map(|v| {
                v.attributes
                    .iter()
                    .map(|&(f, val)| substrate_ml::association_rule_mining::Item::new(f, val))
                    .collect()
            })
            .collect();

        Ok(substrate_ml::apriori_mining::mine_apriori_rules(&rows, &thresholds))
    }
}
