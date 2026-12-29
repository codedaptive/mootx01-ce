use super::VaultJobRecord;

/// A stored job: the record plus its start time on the ledger's clock.
pub(super) struct VaultJobEntry {
    pub(super) record: VaultJobRecord,
    pub(super) started_millis: u64,
}
