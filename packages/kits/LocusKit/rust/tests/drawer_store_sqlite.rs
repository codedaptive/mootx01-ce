//! Integration tests for `SqliteDrawerStore`, in two categories:
//!
//! 1. **Parity tests**: the behavioural assertions of the `InMemoryDrawerStore`
//!    unit tests (`src/drawer_store_inmemory/tests/`), run through `SqliteDrawerStore` to
//!    confirm both backends behave the same at the `DrawerStore` surface.
//!
//! 2. **SQLite-specific tests**: reopen-from-disk round-trip. Write, drop the
//!    store, reopen the same path, confirm rows survive. This is the one property
//!    `InMemoryDrawerStore` cannot exhibit.
//!
//! Each test opens a fresh `SqliteDrawerStore` at a file inside its own
//! `ScratchDir` (see `tests/scratch.rs`), a uniquely named directory with a
//! `uuid::Uuid::new_v4()` suffix. The `TempDb` guard below owns that directory
//! and removes it on drop, on pass and on panic, taking the file and its
//! `-wal` / `-shm` siblings with it.
//!
//! The tests live in `drawer_store_sqlite/`, one file per behaviour; `support.rs` holds their shared setup.

mod support;
mod manifest_meta;
mod drawer_crud;
mod supersession_cascade;
mod mutate_bitmaps;
mod expunge_gated;
mod expunge_s3_refused_sibling;
mod expunge_outcome;
mod attacker_lineage_join;
mod tunnel_kg_fact_crud;
mod kg_active_filter;
mod diary;
mod recall_trace;
mod mark_recall_traces_used;
mod prune_recall_traces;
mod summary_surface;
mod reopen_round_trip;
mod reopen_mutations;
mod bounded_recall_never_empty;
mod all_kg_facts_including_retired;
mod durable_newtype_forwarding;
mod tombstoned_rows_without_expunge_audit;
mod bounded_desc_tie_break;
mod arc_dyn_bounded_desc;
mod wing_reads_many_rooms;
