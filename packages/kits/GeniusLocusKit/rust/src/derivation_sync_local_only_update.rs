//! Recognizes an update that touches only device-local columns of a derived table.
use crate::derivation_receiver::DerivationTransferTables;
use persistence_kit::{StorageEvent, TableChange};

/// True when `change` is an update whose changed columns are all excluded from sync
/// for its table in `DerivationTransferTables::tables`; an empty changed set counts.
///
/// Such an update carries nothing a peer receives (ConvergenceKit storm-kills an
/// update of excluded columns only), so the derived observer drops it before its
/// outbound check. Authorized late, after a pull deleted the source drawer, the
/// check denies it and the observer would turn the denial into a retraction tombstone.
/// An update without `changed_columns`, or on a table with no excluded columns, is not local-only.
pub(crate) fn is_local_only_update(change: &TableChange) -> bool {
    let (StorageEvent::Update, Some(columns)) = (change.event, change.changed_columns.as_ref()) else { return false };
    DerivationTransferTables::tables().iter()
        .find(|table| table.name == change.table)
        .is_some_and(|table| !table.excluded_columns.is_empty()
            && columns.iter().all(|column| table.excluded_columns.contains(column)))
}
