// row_attribute_view/row_audit_entry_impl.rs
//
// Inherent impl of `RowAuditEntry`: its constructor.

use substrate_types::HLC;

use super::{RowAuditEntry, RowAuditValue};

impl RowAuditEntry {
    pub fn new(
        row_id: u128,
        tier: impl Into<String>,
        field_path: impl Into<String>,
        hlc: HLC,
        value: RowAuditValue,
    ) -> Self {
        Self {
            row_id,
            tier: tier.into(),
            field_path: field_path.into(),
            hlc,
            value,
        }
    }
}
