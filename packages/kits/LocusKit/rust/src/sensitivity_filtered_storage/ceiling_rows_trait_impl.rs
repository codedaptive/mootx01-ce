use super::*;

impl RowStore for CeilingRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.base.insert(t, v) }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.base.upsert(t, v, c)
    }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> {
        self.base.update(t, v, p)
    }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.base.delete(t, p) }
    fn insert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        admit(&v, AdjectiveSensitivity::from_raw(self.ceiling.load(Ordering::Acquire)))?;
        self.base.insert_sync(t, v)
    }
    fn upsert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        admit(&v, AdjectiveSensitivity::from_raw(self.ceiling.load(Ordering::Acquire)))?;
        self.base.upsert_sync(t, v, c)
    }
    /// An inbound tombstone deletes nothing (returns 0) when any row it matches
    /// is held here above the ceiling (module doc); otherwise it is forwarded,
    /// and the inbound seam below applies its drawers rules to it: it may refuse
    /// it, returning the error (S-3: a drawer this device knows was ever
    /// accepted; R-7: a gone row's id that cannot be ledgered, or an estate with
    /// no readable `estate_uuid`), and it records each gone row it deletes in
    /// `erasure_ledger` (LOCUSKIT_SPEC § R-7). A delete this guard blocks never
    /// reaches it, so it ledgers nothing.
    /// The guard reads every row the delete's own predicate matches, with no
    /// limit: the engine's tombstone predicate names the UUID and both text
    /// spellings of it, so one key can match two rows (one per letter case), and
    /// checking only the first would let a normal twin carry the delete onto a
    /// secret row.
    fn delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        let held = self.base.query(t, Some(p), &[], None, None)?;
        let ceiling = AdjectiveSensitivity::from_raw(self.ceiling.load(Ordering::Acquire));
        if held.iter().any(|row| exceeds_ceiling(&row.values, ceiling)) {
            return Ok(0);
        }
        self.base.delete_sync(t, p)
    }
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
