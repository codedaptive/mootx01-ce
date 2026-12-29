//! Setup: the row store and the dataset store behind one probe, and the cell collector.

use super::*;

// ─────────────────────────────────────────────────────────────────
// The two stores behind one probe
// ─────────────────────────────────────────────────────────────────

/// A store the matrix runs against: the tags of the rows a predicate matches.
pub(super) trait Probe {
    /// The sorted tags of the rows `predicate` matches.
    fn matching(&self, predicate: &StoragePredicate) -> Vec<String>;
}

/// The InMemory row store. `matching` reads `query`, and checks that `count`
/// agrees with it.
pub(super) struct RowProbe(pub(super) InMemoryStorage);

impl Probe for RowProbe {
    /// The sorted tags `query` returns for `predicate`; panics if `count`
    /// gives a different number.
    fn matching(&self, predicate: &StoragePredicate) -> Vec<String> {
        let store = self.0.row_store();
        let rows = store
            .query(NULLS, Some(predicate), &[], None, None)
            .expect("query");
        let counted = store.count(NULLS, Some(predicate)).expect("count");
        assert_eq!(
            counted,
            rows.len(),
            "count and query disagree on {predicate:?}"
        );
        tags(rows.into_iter().map(|row| row.values))
    }
}

/// The InMemory dataset store, reached through `Storage::dataset_store`.
pub(super) struct DatasetProbe {
    pub(super) _storage: InMemoryStorage,
    pub(super) store: Arc<dyn DatasetStore>,
    pub(super) id: Uuid,
}

impl Probe for DatasetProbe {
    /// The sorted tags `query_rows` returns for `predicate`.
    fn matching(&self, predicate: &StoragePredicate) -> Vec<String> {
        let rows = self
            .store
            .query_rows(self.id, Some(predicate), &[], None, None, None)
            .expect("query_rows");
        tags(rows.into_iter().map(|row| row.values))
    }
}

/// A row-store probe over the fixture rows named in `rows`.
pub(super) fn row_probe(rows: &[&str]) -> RowProbe {
    RowProbe(nulls_store(rows))
}

/// A dataset-store probe: a new dataset with the fixture columns and no
/// primary key, holding the fixture rows named in `rows`.
pub(super) fn dataset_probe(rows: &[&str]) -> DatasetProbe {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let store = storage.dataset_store().expect("dataset store");
    let id = Uuid::new_v4();
    store
        .create_dataset(
            id,
            &DatasetSchema {
                columns: fixture_columns(),
                primary_key_column: None,
            },
            &[],
        )
        .expect("create dataset");
    let fixture: Vec<Row> = rows.iter().map(|tag| fixture_row(tag)).collect();
    store.append_rows(id, &fixture).expect("append rows");
    DatasetProbe {
        _storage: storage,
        store,
        id,
    }
}

/// Collects the cells of one test and reports every mismatch at once.
pub(super) struct Cells<'a> {
    pub(super) probe: &'a dyn Probe,
    pub(super) failures: Vec<String>,
}

impl<'a> Cells<'a> {
    /// No cells checked yet, over `probe`.
    pub(super) fn new(probe: &'a dyn Probe) -> Self {
        Cells {
            probe,
            failures: Vec::new(),
        }
    }

    /// `predicate` matches exactly `expected`.
    pub(super) fn only(&mut self, label: &str, predicate: StoragePredicate, expected: &[&str]) {
        let actual = self.probe.matching(&predicate);
        let expected = sorted(expected);
        if actual != expected {
            self.failures
                .push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }

    /// `predicate` matches exactly `expected`, and `Not(predicate)` exactly
    /// `expected_not`.
    pub(super) fn both(
        &mut self,
        label: &str,
        predicate: StoragePredicate,
        expected: &[&str],
        expected_not: &[&str],
    ) {
        self.only(label, predicate.clone(), expected);
        self.only(&format!("Not({label})"), not(predicate), expected_not);
    }

    /// Fails the test, listing every differing cell, if any cell differed.
    pub(super) fn finish(self) {
        assert!(
            self.failures.is_empty(),
            "{} cell(s) differ:\n{}",
            self.failures.len(),
            self.failures.join("\n")
        );
    }
}
