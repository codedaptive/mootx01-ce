//! palace_pump — the outbound data pump: MOOTx01's data model → MemPalace over
//! its live MCP server.
//!
//! Live-transport sibling of `ExchangeAdapter` (which writes the JSON exchange
//! document to disk). Notes go as drawers (`run`: args from
//! `palace_pump_mapping::make_args`, id read back with
//! `palace_response_parsing::parse_add_drawer_id`); the four nouns go by
//! `run_items` (calls from `palace_pump_mapping::call`, id read back with
//! `parse_assigned_id`). Each write is verified by reading it back with the
//! noun's own read tool: a drawer by `get_drawer` of its id (MemPalace search
//! has no stable id), a tunnel by `list_tunnels`, a KG fact by `kg_query` on its
//! subject, a diary entry by `diary_read` for its agent. Drains are
//! paced by `delay_per_item`. `palace_drift_detector` diffs the live tools/list
//! against the expected manifest BEFORE any write.
//!
//! The [`CheckpointQueue`] is the checkpoint: each note or item is a job file, so a
//! crash mid-run resumes from `pending/`, not from zero.
//!
//! ## Why a self-contained checkpoint queue
//!
//! A small dependency-free filesystem queue local to this module provides the
//! maildir-style "queue is the checkpoint" semantics.

mod checkpoint_queue;
mod palace_item_job_payload;
mod palace_pump_check_drift;
mod palace_pump_drain;
mod palace_pump_drain_items;
mod palace_pump_enqueue;
mod palace_pump_enqueue_items;
mod palace_pump_error;
mod palace_pump_item_result;
mod palace_pump_new;
mod palace_pump_result;
mod palace_pump_run;
mod palace_pump_run_items;
mod palace_pump_verify_item;
mod pump_job_payload;

pub use checkpoint_queue::CheckpointQueue;
pub use palace_item_job_payload::PalaceItemJobPayload;
pub use palace_pump_error::PalacePumpError;
pub use palace_pump_item_result::PalacePumpItemResult;
pub use palace_pump_result::PalacePumpResult;
pub use pump_job_payload::PumpJobPayload;

/// Drives the outbound pump. Reads an estate's drawers as `Vec<NoteIR>`
/// (`run`) or takes the caller's `PalaceItem`s (`run_items`), enqueues each as a checkpoint
/// job, then paced-drains, writing each to MemPalace and verifying it by reading
/// it back with its noun's read tool.
pub struct PalacePump {
    delay_per_item: std::time::Duration,
}
