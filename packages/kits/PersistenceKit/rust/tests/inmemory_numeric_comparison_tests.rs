//! InMemory numeric predicate comparison (S-261). An `Int` and a `Float`
//! compare by exact numeric value, as SQLite compares an INTEGER with a REAL.
//! A scalar NaN makes `Eq`, `Neq`, `Lt`, `Lte`, `Gt` and `Gte` UNKNOWN.
//! In a non-empty `In`, a NaN column is UNKNOWN, and a NaN member yields
//! UNKNOWN unless another member matches; an empty list is FALSE. `Not`,
//! `And` and `Or` follow S-233 (`inmemory_null_semantics_tests`).
//!
//! The rule is the predicate evaluator's alone. Upsert conflict search and
//! nested array elements keep their stored comparison; explicit NULL, LIKE and
//! bitmask leaves keep their own policies. Controls for these are in `controls.rs`; the
//! unchanged total sort is gated separately by `dataset_sort_order_tests` (I-26).
//!
//! Values are kept as written: the InMemory stores apply no column affinity,
//! so an `Int` and a `Float` can meet in one column. Predicates run on the row
//! store (`query`, `count`, `update`, `delete`) and on the dataset store
//! (`query_rows`). The golden pairs are the SQLite-exact comparisons in
//! `golden`; each runs in both directions, through every operator and `In`,
//! with its `Not`. The neighbours of 2^63 are bit patterns (`f64::from_bits`).
//! No test waits on a clock or a sleep.

use persistence_kit::dataset_store::{DatasetSchema, DatasetStore};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::schema::{
    ColumnDeclaration, IndexDeclaration, SchemaDeclaration, TableDeclaration,
};
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, StorageRow, TypedValue};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

mod support;
mod probe_support;
mod cells_support;
mod golden_support;
mod candidate_store_support;
mod candidate_case_support;
mod mutation_support;
mod comparison_matrix;
mod mutations;
mod controls;

use support::*;
use probe_support::*;
use cells_support::*;
use golden_support::*;
use candidate_store_support::*;
use candidate_case_support::*;
use mutation_support::*;
