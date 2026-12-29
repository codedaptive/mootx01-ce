//! Paged cursor over recall results.
//!
//! This cursor is synchronous because the persistence-kit Rust trait is sync.
//! The page-boundary contract (`page_index`, `is_last`, hydration semantics)
//! is shared across both ports, and the conformance vectors pin it in each.
//!
//! ## Hydration
//!
//! `HydrationLevel` is applied at page-emission time (on each
//! `next_page()` call). `BitmapOnly` strips the `content` field so
//! callers receive only the bitmap / metadata surface (spec § 7.3
//! lightest tier); `Structured` and `Full` both return rows unchanged
//! at this tier — both pass through the full in-memory `Drawer`.
//!
//! ## Empty corpus
//!
//! An empty row set emits exactly one final page with `rows.is_empty()`
//! and `is_last = true`. Callers iterate uniformly without
//! special-casing the zero-row corpus.
//!
//! Per spec §§ 7.8.4 / 7.3 / 7.4.

mod recall_page;
mod recall_stream_methods;
mod recall_stream_struct;
#[cfg(test)]
mod tests;

pub use self::recall_page::RecallPage;
pub use self::recall_stream_struct::RecallStream;
