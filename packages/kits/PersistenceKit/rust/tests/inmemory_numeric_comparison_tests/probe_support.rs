//! Setup: the row store and the dataset store behind one probe.

use super::*;

// ─────────────────────────────────────────────────────────────────
// The two stores behind one probe
// ─────────────────────────────────────────────────────────────────

/// A store the matrix runs against: the tags of the rows a predicate matches.
pub(super) trait Probe {
    /// Names the store in failure messages.
    fn name(&self) -> &'static str;
    /// The sorted tags of the rows `predicate` matches.
    fn matching(&self, predicate: &StoragePredicate) -> Vec<String>;
    /// The `count` of the rows `predicate` matches, where the store counts.
    fn count(&self, predicate: &StoragePredicate) -> Option<usize>;
}

/// The InMemory row store over `table`, which holds the fixture rows.
pub(super) struct RowProbe {
    pub(super) table: &'static str,
    pub(super) storage: InMemoryStorage,
}

impl Probe for RowProbe {
    fn name(&self) -> &'static str {
        "row store"
    }

    fn matching(&self, predicate: &StoragePredicate) -> Vec<String> {
        tags(
            self.storage
                .row_store()
                .query(self.table, Some(predicate), &[], None, None)
                .expect("query"),
        )
    }

    fn count(&self, predicate: &StoragePredicate) -> Option<usize> {
        Some(
            self.storage
                .row_store()
                .count(self.table, Some(predicate))
                .expect("count"),
        )
    }
}

/// The InMemory dataset store, reached through `Storage::dataset_store`.
pub(super) struct DatasetProbe {
    pub(super) _storage: InMemoryStorage,
    pub(super) store: Arc<dyn DatasetStore>,
    pub(super) id: Uuid,
}

impl Probe for DatasetProbe {
    fn name(&self) -> &'static str {
        "dataset store"
    }

    fn matching(&self, predicate: &StoragePredicate) -> Vec<String> {
        tags(
            self.store
                .query_rows(self.id, Some(predicate), &[], None, None, None)
                .expect("query_rows"),
        )
    }

    fn count(&self, _predicate: &StoragePredicate) -> Option<usize> {
        None
    }
}

/// A dataset store holding `rows` under `columns`, with no primary key.
pub(super) fn dataset_probe(columns: Vec<ColumnDeclaration>, rows: Vec<Row>) -> DatasetProbe {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let store = storage.dataset_store().expect("dataset store");
    let id = Uuid::new_v4();
    store
        .create_dataset(id, &DatasetSchema { columns, primary_key_column: None }, &[])
        .expect("create dataset");
    store.append_rows(id, &rows).expect("append rows");
    DatasetProbe {
        _storage: storage,
        store,
        id,
    }
}

/// Both stores holding one row, tagged `stored`, whose `x` is `value`.
pub(super) fn single_value_probes(value: &TypedValue) -> (RowProbe, DatasetProbe) {
    let columns = || vec![ColumnDeclaration::text("tag"), x_column(value)];
    let rows = vec![row("stored", &[("x", value.clone())])];
    (
        RowProbe {
            table: NUMBERS,
            storage: open_table(numbers_table(columns()), Vec::new(), rows.clone()),
        },
        dataset_probe(columns(), rows),
    )
}
