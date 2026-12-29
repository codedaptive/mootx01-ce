//! The texts a once-accepted memory's refusals carry. They share one file
//! because the erase message ends with the owner path, word for word.

/// The owner path a once-accepted memory's refusals name:
/// who must act, never how. No row-level erase outside the agent surface
/// exists, so the estate owner removes such a memory only with its whole
/// estate (moot-mgr's estate destroy). An agent that runs as the owner's user
/// can usually reach that control, so the text names the owner and tells the
/// agent not to act for them, and never names the destroy.
pub const EVER_ACCEPTED_OWNER_PATH: &str =
    "only the estate owner can remove it; ask the owner rather than act for them";

/// The `gate_refused` message `moot_erase_memory` returns for a memory that
/// was ever accepted (LOCUSKIT_SPEC § S-3): an agent
/// confirmation never erases it, whatever state it has moved to since.
pub const EVER_ACCEPTED_ERASE_MESSAGE: &str = "erase failed: this memory was accepted, and accepted memories are \
     audit-grade: no agent confirmation can erase one, even after it is contested, superseded or \
     withdrawn; only the estate owner can remove it; ask the owner rather than act for them";
