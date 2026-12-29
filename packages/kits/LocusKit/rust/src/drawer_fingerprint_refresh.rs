use std::collections::BTreeMap;

use persistence_kit::*;

use crate::drawer_fingerprint::{uuid_text, EstateFingerprintFamilies};
use crate::fact_source_regrade::{estate_identity, text};

pub fn backfill(storage: &dyn Storage) -> Result<usize, crate::error::LocusKitError> {
    crate::schema::open_current(storage, false)?;
    let mut rewritten = 0usize;
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        rewritten = 0;
        let rows = txn.row_store();
        let (estate_uuid, _) = estate_identity(rows.as_ref())?;
        let families = EstateFingerprintFamilies::new(uuid_text(&estate_uuid));
        let mut undecodable = 0usize;
        let stored = rows.query("drawers", None,
            &[OrderClause::new(Column::new("drawers", "id"), OrderDirection::Ascending)], None, None)?;
        for row in stored {
            let Some(fingerprint) = refreshed_fingerprint(&row, &families) else {
                continue;
            };
            let Ok(fingerprint) = fingerprint else {
                undecodable += 1;
                continue;
            };
            rows.update("drawers", BTreeMap::from([("content_fingerprint".to_string(), TypedValue::Blob(fingerprint))]),
                &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(text(row.get("id")))))?; // id-binding: stored-row key
            rewritten += 1;
        }
        if undecodable > 0 {
            eprintln!("[locus_kit] fingerprint refresh: {undecodable} drawer row(s) did not decode; their stored fingerprint was kept");
        }
        Ok(())
    }).map_err(crate::error::LocusKitError::Storage)?;
    Ok(rewritten)
}

fn refreshed_fingerprint(row: &StorageRow, families: &EstateFingerprintFamilies) -> Option<Result<Vec<u8>, ()>> {
    let Ok(drawer) = crate::drawer_store_inmemory::drawer_from_row(row) else {
        return Some(Err(()));
    };
    let fingerprint = families.fingerprint(&drawer).wire_bytes().to_vec();
    match row.get("content_fingerprint") {
        Some(TypedValue::Blob(stored)) if *stored == fingerprint => None,
        _ => Some(Ok(fingerprint)),
    }
}
