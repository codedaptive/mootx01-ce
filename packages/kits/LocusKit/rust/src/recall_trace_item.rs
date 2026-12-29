//! RecallTraceItem — the "later two-source reward" hook noun.
//!
//! A recall stamps one `RecallTraceItem` per returned drawer row, capped by
//! `frame.trace_limit`: `Some(n)` stamps at most the first `n` rows and
//! `None` (the default) stamps none. The reward source reads
//! the trace to distinguish rows the user acted on (`used == true`) from rows
//! returned but ignored (`used == false`) (NEURONKIT_SPEC § 9 C-15).
//! Bradley-Terry (cookbook §8.12) consumes this distinction when computing
//! tournament weights.
//!
//! The `used` flag is bit 0 of `operational_bitmap` — no stored `bool`
//! field appears on this struct (schema invariant: all boolean state lives
//! in Int64 bitmap fields). The accessor method follows the canonical
//! bitmap-patterns contract.
//!
//! ## Bitmap reservation for RecallTraceItem.operational_bitmap
//!
//!   bit 0   used          ASSIGNED — true when the recalled row was
//!                         marked used by `mark_recall_trace_used` or
//!                         `mark_recall_traces_used`; the reward source
//!                         reads it (NEURONKIT_SPEC § 9 C-15).
//!   bits 1–63  FREE (63 bits headroom).

mod recall_trace_item_methods;
mod recall_trace_item_struct;
#[cfg(test)]
mod tests;

pub use self::recall_trace_item_struct::RecallTraceItem;
