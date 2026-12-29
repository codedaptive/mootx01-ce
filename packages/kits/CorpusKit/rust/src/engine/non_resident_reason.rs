#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonResidentReason {
    LedgerRefusal,
    DiskBacked,
    DropAwaitingRebuild,
}
