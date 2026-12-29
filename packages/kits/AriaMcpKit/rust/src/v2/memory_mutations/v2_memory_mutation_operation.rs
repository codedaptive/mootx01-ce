//! `V2MemoryMutationOperation`: the public identity of one memory mutation.

/// Stable public operation identity.  These names are the only bridge from
/// the selected catalogue to this direct typed service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2MemoryMutationOperation {
    UpdateMemory,
    WithdrawMemory,
    EraseMemory,
    ConfirmMemory,
    MoveMemory,
    LinkMemories,
    ReviewTunnel,
}
