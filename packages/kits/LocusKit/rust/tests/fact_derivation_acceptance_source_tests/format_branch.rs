// codechi:test rit
//! The format branch through a source agrees with the direct `glk_estate_format` read and reads no GLK data.
//!
//! One behaviour's test with the tripwire storage only it uses, so this file runs past 150 lines.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use locus_kit::error::LocusKitError;
use locus_kit::fact_derivation_acceptance_source::{FactDerivationAcceptancePointer, FactDerivationAcceptanceSource};
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use persistence_kit::*;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

use super::support::{GLK_FORMAT_KIT, GLK_FORMAT_TABLE, ACCEPTANCE_TABLE, bare_storage};

// --- Sources ------------------------------------------------------------------

/// Answers the format question from a fixture estate format: `None` is no GLK
/// ledger (`false`), `Some(None)` a ledger with no format row (an error), and
/// `Some(Some((major, minor)))` true iff the format is 1.11 or later. The same
/// data the fixture writes into `glk_estate_format`.
struct FormatSource {
    format: Option<Option<(i64, i64)>>,
}

impl FactDerivationAcceptanceSource for FormatSource {
    fn carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError> {
        match self.format {
            None => Ok(false),
            Some(None) => Err(LocusKitError::InvalidContent("registered estate format missing".into())),
            Some(Some((major, minor))) => Ok(major > 1 || (major == 1 && minor >= 11)),
        }
    }

    fn acceptance_pointer(&self, _work_key_digest: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError> {
        Ok(None)
    }
}

// --- Tripwire storage -----------------------------------------------------------

/// Whether `table` is one of the two GLK tables the source replaces.
fn is_glk_table(table: &str) -> bool {
    table == GLK_FORMAT_TABLE || table == ACCEPTANCE_TABLE
}

/// A storage that forwards everything to `inner` and records each read of the
/// `GLKEstateFormat` ledger version and each query, projected query or count of
/// a GLK table made through its row store.
struct Tripwire {
    inner: Arc<dyn Storage>,
    reads: Arc<Mutex<Vec<String>>>,
}

impl Tripwire {
    /// Wraps `inner` with an empty read record.
    fn over(inner: Arc<dyn Storage>) -> Self {
        Tripwire { inner, reads: Arc::new(Mutex::new(Vec::new())) }
    }

    /// The GLK reads recorded so far.
    fn reads(&self) -> Vec<String> {
        self.reads.lock().unwrap().clone()
    }

    /// Records `what` when `kit_id` is the GLK format ledger.
    fn note_kit(&self, kit_id: &str, what: &str) {
        if kit_id == GLK_FORMAT_KIT {
            self.reads.lock().unwrap().push(format!("{what}({kit_id})"));
        }
    }
}

impl Storage for Tripwire {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(TripwireRows { inner: self.inner.row_store(), reads: Arc::clone(&self.reads) })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        if is_glk_table(name) {
            self.reads.lock().unwrap().push(format!("table_exists({name})"));
        }
        self.inner.table_exists(name)
    }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.note_kit(kit_id, "current_schema_version_for");
        self.inner.current_schema_version_for(kit_id)
    }
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.note_kit(kit_id, "schema_ledger_version_for");
        self.inner.schema_ledger_version_for(kit_id)
    }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}

/// The tripwire's row store: forwards everything and records reads of a GLK table.
struct TripwireRows {
    inner: Arc<dyn RowStore>,
    reads: Arc<Mutex<Vec<String>>>,
}

impl TripwireRows {
    /// Records `what` when `table` is a GLK table.
    fn note(&self, table: &str, what: &str) {
        if is_glk_table(table) {
            self.reads.lock().unwrap().push(format!("{what}({table})"));
        }
    }
}

impl RowStore for TripwireRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflict_columns: &[String]) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order_by: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.note(table, "query");
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.note(table, "query_projected");
        self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
    }
    fn query_projected_skip_corrupt(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.note(table, "query_projected_skip_corrupt");
        self.inner.query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
    }
    fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order_by: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.note(table, "query_skip_corrupt");
        self.inner.query_skip_corrupt(table, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.note(table, "count");
        self.inner.count(table, predicate)
    }
}

/// The fixture `GLKEstateFormat` schema: `glk_estate_format(id, major, minor)`.
fn glk_format_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(GLK_FORMAT_KIT, 1, vec![TableDeclaration::new(
        GLK_FORMAT_TABLE,
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("major"), ColumnDeclaration::int("minor")],
        vec!["id".into()],
    )])
}

/// A bare storage carrying the fixture format `format` (see `FormatSource`).
fn storage_with_format(format: Option<Option<(i64, i64)>>) -> Arc<dyn Storage> {
    let storage = bare_storage();
    let Some(row) = format else { return storage; };
    storage.open(&glk_format_schema()).expect("open GLK format schema");
    if let Some((major, minor)) = row {
        storage.row_store().upsert(GLK_FORMAT_TABLE, BTreeMap::from([
            ("id".to_string(), TypedValue::Text("estate-format".into())),
            ("major".to_string(), TypedValue::Int(major)),
            ("minor".to_string(), TypedValue::Int(minor)),
        ]), &["id".to_string()]).expect("format row");
    }
    storage
}

// --- Tests ----------------------------------------------------------------------

/// The format branch through a source gives the direct `glk_estate_format` answer
/// on the same data, and reads neither the GLK ledger version nor the table.
#[test]
fn format_branch_agrees_with_the_old_read() {
    let cases: [(&str, Option<Option<(i64, i64)>>); 5] = [
        ("no GLK ledger", None),
        ("1.10", Some(Some((1, 10)))),
        ("1.11", Some(Some((1, 11)))),
        ("2.0", Some(Some((2, 0)))),
        ("ledger, no row", Some(None)),
    ];
    for (name, format) in cases {
        let inner = storage_with_format(format);
        let old = FactDerivationBindingStore::has_protocol_schema(inner.as_ref()).map_err(|_| ());
        let without_source =
            FactDerivationBindingStore::has_protocol_schema_with_acceptance_source(inner.as_ref(), None).map_err(|_| ());
        assert_eq!(without_source, old, "{name}: no source is today's read");
        let tripwire = Tripwire::over(Arc::clone(&inner));
        let source = FormatSource { format };
        let seam = FactDerivationBindingStore::has_protocol_schema_with_acceptance_source(&tripwire, Some(&source))
            .map_err(|_| ());
        assert_eq!(seam, old, "{name}: the source agrees with the old read");
        assert!(tripwire.reads().is_empty(), "{name}: the seam read GLK: {:?}", tripwire.reads());
    }
}
