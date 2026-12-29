use super::*;

impl RowStore for InboundRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.base.insert(t, v) }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.base.upsert(t, v, c)
    }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> {
        self.base.update(t, v, p)
    }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.base.delete(t, p) }
    fn insert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.write_sync(t, v, &|rows, v| rows.insert_sync(t, v))
    }
    fn upsert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.write_sync(t, v, &|rows, v| rows.upsert_sync(t, v, c))
    }
    fn delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.guarded_delete_sync(t, p) }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.base.query(t, p, o, l, f)
    }
    fn query_projected(&self, t: &str, c: &[&str], p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.base.query_projected(t, c, p, o, l, f)
    }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> { self.base.count(t, p) }
    fn count_grouped(&self, t: &str, g: &persistence_kit::GroupKey, p: Option<&StoragePredicate>) -> StorageResult<Vec<persistence_kit::RowGroupCount>> {
        self.base.count_grouped(t, g, p)
    }
    fn query_skip_corrupt(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.base.query_skip_corrupt(t, p, o, l, f)
    }
    fn query_projected_skip_corrupt(&self, t: &str, c: &[&str], p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.base.query_projected_skip_corrupt(t, c, p, o, l, f)
    }
    fn query_as_of(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>, a: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> {
        self.base.query_as_of(t, p, o, l, f, a)
    }
    fn query_projected_as_of(&self, t: &str, c: &[&str], p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>, a: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> {
        self.base.query_projected_as_of(t, c, p, o, l, f, a)
    }
    fn query_skip_corrupt_as_of(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>, a: Option<substrate_types::AsOfCoordinate>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.base.query_skip_corrupt_as_of(t, p, o, l, f, a)
    }
}
