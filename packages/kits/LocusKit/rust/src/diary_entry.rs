//! Diary entry struct.
//!
//! A first-person record written by an agent. Diary entries are the
//! audit trail of what an agent thought, did, or learned at a point in
//! time. They live alongside drawers in the MemPalace surface but are
//! queried separately so that an agent's diary can be read back
//! chronologically.
//!
//! `wing` defaults conventionally to `wing_<agent_name>` and `room` to
//! `"diary"` (callers honour the convention; the type does not enforce
//! it). The wing-per-agent convention exists so that one agent's diary
//! cannot leak into another's search results when wing filtering is
//! applied.
//!
//! `embedding_model_id` is carried on this type for the same reason as
//! on `Drawer`: the modelID-tagging contract must be enforceable on every
//! row, even though this type does not generate embeddings.
//!
//! `tombstoned_at` and `removed_by_batch` are fields on this type, so the
//! row shape already carries the soft-delete state.

mod diary_entry_new;
mod diary_entry_struct;
#[cfg(test)]
mod tests;

pub use self::diary_entry_struct::DiaryEntry;
