//! kg_fact_search_projection_backfill.rs
//!
//! One-shot, re-runnable backfill that populates `kg_facts.searchProjection`
//! and `kg_facts.searchProjectionVersion` for rows the v19 → v20 migration
//! added those columns to.
//!
//! Run ONLY by `mootx01 upgrade` — Bob's ruling makes upgrade the sole
//! migration vehicle: no detection or prompting lives anywhere else (not
//! serve, not install, not the App, not an MCP tool).
//!
//! Design invariant:
//!
//!   EVERY FAILURE PATH LEAVES A WORKING ESTATE AT THE CANONICAL PATH.
//!
//! The run does not use a clone, verify, swap sequence because filling two
//! columns is per-row atomic: each UPDATE sets searchProjection and
//! searchProjectionVersion together, so the row is always in one of two
//! readable shapes. A crash mid-run is completed by the next run.
//! Idempotence: rows whose searchProjectionVersion already equals the target
//! version are skipped — a second run over a fully-projected estate reports
//! scanned: 0.
//!
//! Alias note: the build function is called with aliases:[] for all backfilled
//! rows. The aliases a fresh extraction would have computed are not stored in
//! any column and cannot be recovered. A backfilled fact matches subject,
//! predicate, and object tokens but not alias synonyms — it ranks slightly
//! below a freshly extracted fact but is visible to recall.

use std::collections::BTreeMap;

use persistence_kit::predicate::StoragePredicate;
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, StorageRow, TypedValue};

use crate::error::LocusKitError;
use crate::schema::open_current;

mod kg_fact_search_projection_backfill_report;
mod run;
#[cfg(test)]
mod tests;

pub use kg_fact_search_projection_backfill_report::KGFactSearchProjectionBackfillReport;
pub use run::run;
