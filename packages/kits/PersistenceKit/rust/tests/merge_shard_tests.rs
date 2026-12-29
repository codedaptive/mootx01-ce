//! `Storage::merge_shard`: the keyed shard merge.
//!
//! A shard is a private SQLite file a bulk-import worker filled; the merge
//! attaches it to the estate connection as `shard`, keyed with the estate's
//! own key, runs the caller's copy statements in one `BEGIN IMMEDIATE`
//! transaction and always detaches it.
//!
//! The foreign-write gate case for this call is `each_ddl_call_waits_alone` in
//! `foreign_write_gate_tests/foreign_ddl.rs`. The sibling `db.key` is the Rust install-key source,
//! so the install-key cases (`merge.rs`, `shard.rs`) are Rust-only.
//! `inmemory_merge_shard_is_feature_gated` covers the InMemory backend, which has no file to attach.

mod support;
mod merge;
mod shard;
