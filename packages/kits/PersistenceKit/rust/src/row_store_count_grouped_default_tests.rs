use std::collections::BTreeMap;

use crate::{
    GroupKey, OrderClause, RowHandle, RowStore, StorageError, StoragePredicate, StorageResult,
    StorageRow, TypedValue,
};

struct DefaultRowStore;

impl RowStore for DefaultRowStore {
    fn insert(&self, _: &str, _: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        unreachable!()
    }

    fn upsert(
        &self,
        _: &str,
        _: BTreeMap<String, TypedValue>,
        _: &[String],
    ) -> StorageResult<RowHandle> {
        unreachable!()
    }

    fn update(
        &self,
        _: &str,
        _: BTreeMap<String, TypedValue>,
        _: &StoragePredicate,
    ) -> StorageResult<usize> {
        unreachable!()
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }

    fn query(
        &self,
        _: &str,
        _: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        unreachable!()
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        unreachable!()
    }
}

#[test]
fn count_grouped_default_is_feature_gated() {
    let rows: &dyn RowStore = &DefaultRowStore;
    assert_eq!(
        rows.count_grouped("items", &GroupKey::Column("name".to_string()), None),
        Err(StorageError::FeatureGated { feature: "countGrouped".to_string() })
    );
}
