use super::*;

pub(super) struct RedactingDatasetStore {
    pub(super) inner: Arc<dyn DatasetStore>,
    pub(super) forms: Arc<PostgresSecretForms>,
}

impl DatasetStore for RedactingDatasetStore {
    fn create_dataset(
        &self,
        id: Uuid,
        schema: &DatasetSchema,
        indexes: &[DatasetIndexDeclaration],
    ) -> StorageResult<()> {
        self.inner.create_dataset(id, schema, indexes).map_err(|e| e.redacted(&self.forms))
    }

    fn append_rows(&self, id: Uuid, rows: &[BTreeMap<String, TypedValue>]) -> StorageResult<()> {
        self.inner.append_rows(id, rows).map_err(|e| e.redacted(&self.forms))
    }

    fn query_rows(
        &self,
        id: Uuid,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        columns: Option<&[String]>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.inner
            .query_rows(id, predicate, order_by, limit, offset, columns)
            .map_err(|e| e.redacted(&self.forms))
    }

    fn column_stats(&self, id: Uuid, column: &str) -> StorageResult<DatasetColumnStats> {
        self.inner.column_stats(id, column).map_err(|e| e.redacted(&self.forms))
    }

    fn drop_dataset(&self, id: Uuid) -> StorageResult<()> {
        self.inner.drop_dataset(id).map_err(|e| e.redacted(&self.forms))
    }
}
