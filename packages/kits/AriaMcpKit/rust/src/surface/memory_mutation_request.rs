//! `MemoryMutationRequest`: the decoded memory mutation operations of the selected v2 surface.

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum MemoryMutationRequest {
    Update(crate::v2::memory_mutations::V2UpdateMemoryRequest),
    Withdraw(crate::v2::memory_mutations::V2WithdrawMemoryRequest),
    Erase(crate::v2::memory_mutations::V2EraseMemoryRequest),
    Confirm(crate::v2::memory_mutations::V2ConfirmMemoryRequest),
    Move(crate::v2::memory_mutations::V2MoveMemoryRequest),
    Link(crate::v2::memory_mutations::V2LinkMemoriesRequest),
    Review(crate::v2::memory_mutations::V2ReviewTunnelRequest),
}
