use super::{erasure_uuid, key_predicate, stamp_in, stored_fact, Write, ERASURES_TABLE};
use crate::error::{CorpusKitError, CorpusKitResult};
use crate::store_unavailable::store_unavailable;
use persistence_kit::{RowStore, StorageError, TypedValue};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// Insert an immutable fact. Validate held source facts before writing so corruption cannot
/// be hidden by a new fact, and validate a held key before accepting a duplicate. Folding
/// never updates another fact.
pub(crate) fn merge_into(rows: &dyn RowStore, source_id: &str, stamp: HLC, write: Write) -> CorpusKitResult<HLC> {
    stamp_in(rows, source_id)?;
    let id = erasure_uuid(source_id, stamp);
    if keyed_fact_in(rows, id)?.is_none() {
        let values = BTreeMap::from([
            ("id".into(), TypedValue::Uuid(id)),
            ("source_id".into(), TypedValue::Text(source_id.to_string())),
            ("physical_time".into(), TypedValue::Int(stamp.physical_time)),
            ("logical_count".into(), TypedValue::Int(i64::from(stamp.logical_count))),
            ("node_id".into(), TypedValue::Int(i64::from(stamp.node_id))),
        ]);
        let inserted = match write {
            Write::Local => rows.insert(ERASURES_TABLE, values),
            Write::Sync => rows.insert_sync(ERASURES_TABLE, values),
        };
        match inserted {
            Ok(_) => {}
            Err(StorageError::DuplicateKey { .. }) => {
                // A concurrent insert may win; accept its duplicate only after validating the held row.
                keyed_fact_in(rows, id)?.ok_or_else(|| CorpusKitError::DecodingFailure("inserted erasure fact is absent".into()))?;
            }
            Err(error) => return Err(store_unavailable("erasure fact insert", error)),
        }
    }
    stamp_in(rows, source_id)?.ok_or_else(|| CorpusKitError::DecodingFailure("inserted erasure fact is absent".into()))
}

fn keyed_fact_in(rows: &dyn RowStore, id: Uuid) -> CorpusKitResult<Option<(String, HLC)>> {
    rows.query(ERASURES_TABLE, Some(&key_predicate(ERASURES_TABLE, id)), &[], Some(1), None).map_err(|e| store_unavailable("erasure fact read", e))?
        .first().map(|row| stored_fact(&row.values)).transpose()
}
