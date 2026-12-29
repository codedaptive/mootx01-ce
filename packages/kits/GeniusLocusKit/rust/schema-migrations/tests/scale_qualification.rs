//! Shared-content 1.1 P6 — large-estate migration qualification driver.
//!
//! NOT part of any CI lane: the single test is `#[ignore]` and requires the
//! `MOOT_SCF_QUAL_DB` environment variable to name a RECOVERABLE CLONE of a
//! real legacy estate (never point it at a live estate — the migration
//! rewrites the corpus lane in place). Run it explicitly:
//!
//! ```text
//! MOOT_SCF_QUAL_DB=/path/to/clone.sqlite \
//!   make test-one DIR=packages/kits/GeniusLocusKit/rust/schema-migrations \
//!   CARGO_TEST_ARGS="--test main scale_qualification::driver::qualify_large_estate_migration -- --ignored --nocapture"
//! ```
//!
//! The driver runs (or RESUMES — kill it mid-rebuild to exercise the
//! cursor-checkpoint resume at scale) the migration, completes the physical
//! reclaim, and prints `QUAL key=value` metric lines for the release
//! evidence: before/after page/freelist counts, database + WAL file bytes,
//! per-table bytes for the retired and rebuilt lanes (emitted as `unavailable`
//! on the linked engine, which has no dbstat), migration duration,
//! indexing progress, reclaim outcome, and post-migration recall latency
//! with direct Drawer-ID hydration proof.

mod driver;
mod probe;
mod support;
mod token_stream_fingerprint;
