//! `moot_memory_list` refusals and cursor retention through the public service
//! (`MemoryListService`) and the production snapshot provider: the
//! `inventory_unavailable` triggers, the snapshot row limit, the cursor caps and
//! the authorization generation check around capture (INTERFACE `moot_memory_list`
//! Errors). Twins of Swift `AriaV2MemoryListTests` and
//! `AriaV2MemoryListProductionSnapshotProviderTests` by name.
//!
//! The tests live in `aria_v2_memory_list_refusal_tests/`, one file per
//! behaviour; the shared helpers are in `aria_v2_memory_list_refusal_tests/support.rs`.

mod support;
mod inventory_unavailable;
mod cursor_retention;
mod request_and_row_limit;
