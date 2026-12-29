// matrix/record_store/helpers.rs — row-value builders, column readers and
// predicates the record store's pieces share.

use persistence_kit::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

use super::MatrixRecordError;

pub(super) type Values = BTreeMap<String, TypedValue>;
pub(crate) fn corrupt(detail: impl Into<String>) -> MatrixRecordError {
    MatrixRecordError::Corrupt(detail.into())
}
pub(crate) fn check_cancel(cancel: &AtomicBool) -> Result<(), MatrixRecordError> {
    if cancel.load(Ordering::Acquire) {
        Err(MatrixRecordError::Cancelled)
    } else {
        Ok(())
    }
}
pub(super) fn values<const N: usize>(pairs: [(&str, TypedValue); N]) -> Values {
    pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
}
pub(super) fn text(s: impl Into<String>) -> TypedValue {
    TypedValue::Text(s.into())
}
pub(super) fn integer(v: &Values, key: &str) -> Result<i64, MatrixRecordError> {
    match v.get(key) {
        Some(TypedValue::Int(n)) => Ok(*n),
        _ => Err(corrupt(format!("invalid {key}"))),
    }
}
pub(super) fn watermark(v: &Values, prefix: &str) -> Result<substrate_types::hlc::HLC, MatrixRecordError> {
    let part = |suffix: &str| {
        integer(v, &format!("{prefix}_{suffix}")).map_err(|_| corrupt("invalid matrix watermark"))
    };
    let narrow = |n: i64| i32::try_from(n).map_err(|_| corrupt("invalid matrix watermark"));
    Ok(substrate_types::hlc::HLC::new(
        part("physical_ms")?,
        narrow(part("logical")?)?,
        narrow(part("node")?)?,
    ))
}
pub(super) fn estate(table: &str, id: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, "estate_id"), text(id.to_lowercase()))
}
pub(super) fn generation(table: &str, id: &str, gen: &str) -> StoragePredicate {
    StoragePredicate::And(vec![
        estate(table, id),
        StoragePredicate::Eq(Column::new(table, "generation"), text(gen)),
    ])
}
pub(super) fn upsert(rows: &dyn RowStore, table: &str, v: Values, key: &[&str]) -> Result<(), MatrixRecordError> {
    rows.upsert(
        table,
        v,
        &key.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
    )?;
    Ok(())
}
