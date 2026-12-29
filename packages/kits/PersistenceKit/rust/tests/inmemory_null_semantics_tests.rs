//! InMemory NULL semantics (S-233): the InMemory row store and the InMemory
//! dataset store evaluate a predicate with SQLite's three-valued logic.
//!
//! A column absent from the row reads as NULL, as one holding
//! `TypedValue::Null` does. A comparison leaf (`Eq`, `Neq`, `Lt`, `Lte`, `Gt`,
//! `Gte`) is UNKNOWN when its column is NULL or its operand is `Null`;
//! `LikePattern` and the bitmask leaves are UNKNOWN when the column is NULL.
//! `In` over an empty list is FALSE on every row, a NULL column included.
//! Over a non-empty list it is UNKNOWN on a NULL column; on a non-null column
//! it is TRUE when a non-null member equals the value, otherwise UNKNOWN when
//! any member is `Null`, otherwise FALSE. `IsNull`, `IsNotNull`, `IsTrue` and
//! `IsFalse` are never UNKNOWN.
//! `Not(UNKNOWN)` is UNKNOWN; `And` is FALSE if any operand is FALSE, else
//! UNKNOWN if any is UNKNOWN, else TRUE; `Or` is TRUE if any operand is TRUE,
//! else UNKNOWN if any is UNKNOWN, else FALSE. A row matches only when the
//! whole predicate is TRUE: query, count, update, delete and dataset
//! `query_rows` all skip an UNKNOWN row.
//!
//! Fixture (both stores): four rows named by `tag`.
//! - `absent`: only `tag`; `t`, `n` and `b` are absent from the row.
//! - `null`:   `t`, `n` and `b` stored as `TypedValue::Null`.
//! - `val`:    `t = "x"`, `n = 5`, `b = 0b110`.
//! - `other`:  `t = "y"`, `n = 9`, `b = 0b001`.
//!
//! Each matrix cell checks a predicate and its `Not`. A comparison,
//! `LikePattern` or bitmask leaf, and an `In` over a non-empty list, is
//! UNKNOWN on the `absent` and `null` rows, so they match neither side of the
//! pair. Two cell sets select or exclude them by design: `In(t, [])` is FALSE
//! on every row, so its `Not` matches all four; `IsNull` matches them and
//! `IsNotNull` does not, and `Not` flips both. A test collects every
//! failing cell and reports them together. No test waits on a clock or a sleep.

use persistence_kit::dataset_store::{DatasetSchema, DatasetStore};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::schema::{
    ColumnDeclaration, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation,
    TableDeclaration,
};
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

/// One test per store for each cell set: `$row` runs it on the row store over
/// `$rows`, `$ds` on the dataset store over the same rows.
macro_rules! on_both_stores {
    ($row:ident, $ds:ident, $cells:ident, $rows:expr) => {
        /// The cell set on the InMemory row store.
        #[test]
        fn $row() {
            let probe = row_probe($rows);
            let mut cells = Cells::new(&probe);
            $cells(&mut cells);
            cells.finish();
        }

        /// The cell set on the InMemory dataset store.
        #[test]
        fn $ds() {
            let probe = dataset_probe($rows);
            let mut cells = Cells::new(&probe);
            $cells(&mut cells);
            cells.finish();
        }
    };
}

mod support;
mod probe_support;
mod mutation_support;
mod index_support;
mod matrix;
mod mutations;
mod index_scan;
mod column_added;

use support::*;
use probe_support::*;
use mutation_support::*;
use index_support::*;
