use super::*;

pub(super) fn inventory_snapshot_error_redacted(
    error: InventorySnapshotError,
    forms: &PostgresSecretForms,
) -> InventorySnapshotError {
    match error {
        InventorySnapshotError::Storage(e) => InventorySnapshotError::Storage(e.redacted(forms)),
        InventorySnapshotError::LimitExceedsProduction { limit, requested, maximum } => {
            InventorySnapshotError::LimitExceedsProduction { limit: forms.redact(&limit), requested, maximum }
        }
        InventorySnapshotError::RowLimitExceeded { table, limit } => {
            InventorySnapshotError::RowLimitExceeded { table: forms.redact(&table), limit }
        }
        unchanged @ InventorySnapshotError::ByteLimitExceeded { .. } => unchanged,
    }
}
