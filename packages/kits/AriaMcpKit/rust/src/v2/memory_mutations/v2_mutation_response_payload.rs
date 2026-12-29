//! `V2MutationResponsePayload`: the per-operation lower outcome of each
//! non-review mutation.

use uuid::Uuid;

/// Per-operation lower outcome of each non-review mutation. The surface hands
/// it to the operation's `V2MemoryMutationConfirmation` builder as wire data;
/// the reply carries only what that builder keeps. Review operations use
/// `tunnel_review` instead of this enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2MutationResponsePayload {
    /// moot_withdraw_memory: the memory id only.
    Withdraw,
    /// moot_erase_memory: `outcome`, `refused_sibling_ids` and the counts live
    /// in `V2MemoryMutationResult` directly; this variant carries no extra
    /// fields.
    Erase,
    /// moot_confirm_memory: the memory id and the constant mutation `confirm`.
    Confirm,
    /// moot_move_memory: the memory id and its placement after the move.
    Move { wing: String, room: String },
    /// moot_link_memories: the endpoints, kind and lifecycle of the tunnel;
    /// its id lives in `V2MemoryMutationResult`.
    Link { from_id: Uuid, to_id: Uuid, kind: String, lifecycle: String },
    /// moot_update_memory: the memory id and the wire-format mutation name
    /// (e.g. `"reject"`, `"set_subject"`).
    Update { mutation: String },
}
