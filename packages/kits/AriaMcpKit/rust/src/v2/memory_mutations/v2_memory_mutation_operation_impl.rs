//! The tool name of each memory mutation operation.

use super::{
    V2MemoryMutationOperation, CONFIRM_MEMORY_TOOL, ERASE_MEMORY_TOOL, LINK_MEMORIES_TOOL, MOVE_MEMORY_TOOL,
    REVIEW_TUNNEL_TOOL, UPDATE_MEMORY_TOOL, WITHDRAW_MEMORY_TOOL,
};

impl V2MemoryMutationOperation {
    pub const fn tool_name(self) -> &'static str {
        match self {
            Self::UpdateMemory => UPDATE_MEMORY_TOOL,
            Self::WithdrawMemory => WITHDRAW_MEMORY_TOOL,
            Self::EraseMemory => ERASE_MEMORY_TOOL,
            Self::ConfirmMemory => CONFIRM_MEMORY_TOOL,
            Self::MoveMemory => MOVE_MEMORY_TOOL,
            Self::LinkMemories => LINK_MEMORIES_TOOL,
            Self::ReviewTunnel => REVIEW_TUNNEL_TOOL,
        }
    }
}
