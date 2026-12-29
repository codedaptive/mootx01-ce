use super::{stored_fact, ERASURES_TABLE};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use substrate_types::hlc::HLC;

pub(crate) fn stamp_in(rows: &dyn RowStore, source_id: &str) -> CorpusKitResult<Option<HLC>> {
    let predicate = StoragePredicate::Eq(Column::new(ERASURES_TABLE, "source_id"), TypedValue::Text(source_id.into()));
    rows.query(ERASURES_TABLE, Some(&predicate), &[], None, None).map_err(|e| store_unavailable("erasure stamp read", e))?
        .iter().map(|row| stored_fact(&row.values).map(|(_, stamp)| stamp)).collect::<CorpusKitResult<Vec<_>>>()
        .map(|stamps| stamps.into_iter().max())
}
