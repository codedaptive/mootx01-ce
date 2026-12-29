/// ObserverSink ledger versions before and after the upgrade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsStoreUpgrade {
    /// Initial version, or zero for a missing store or ledger entry.
    pub from_version: i32,
    /// Version after the upgrade or no-op.
    pub to_version: i32,
}
