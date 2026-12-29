//! `MemoryListService` paging, cursor checks, argument decoding, the revision
//! vector shared with Swift, and event-time ordering.
//!
//! The tests live in `aria_v2_memory_list_tests/`: one file per behaviour, with the
//! fixture snapshot provider and row builders in `support.rs`.

mod support;

mod cursor_paging;
mod decode;
mod event_time_order;
mod revision;
