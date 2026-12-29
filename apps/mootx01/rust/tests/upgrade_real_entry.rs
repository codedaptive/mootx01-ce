//! Real-entry gates for `mootx01 upgrade --backfill-only`: the built binary runs
//! against a registered plaintext estate under a scratch HOME and XDG_DATA_HOME,
//! through the real dispatcher, the real estate-only route and the real report.
//!
//! - `newer_schema`: a LocusKit ledger stamped newer than this build is refused
//!   at the `schema` step, with no rerun advice and no later step run.
//! - `foreign_estate`: a foreign populated estate fails closed before the matrix
//!   step.
//! - `floor_regrade`: the fact source re-grade repair marks the stored whole
//!   floor of an old active fact whose source is empty or absent, once.
//!
//! Shared setup is in `support`; the floor gate's fixture in `floor_fixture`.

#![cfg(unix)]

mod floor_fixture;
mod floor_regrade;
mod foreign_estate;
mod newer_schema;
mod support;
