//! `converge_canonical_payloads`: rewrites every Rust-format canonical row in the shared format.

use std::sync::Arc;

use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::KGFactCanonicalValue;
use persistence_kit::{Column, OrderClause, Storage, StorageRow, TypedValue};
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{CanonicalPayloadConvergenceError, CanonicalPayloadConvergenceReport};

const PAGE_SIZE: usize = 256;
const CANONICAL: &str = "kg_fact_canonical_values";

fn failure(e: impl std::fmt::Display) -> CanonicalPayloadConvergenceError {
    CanonicalPayloadConvergenceError::Storage(e.to_string())
}

pub fn converge_canonical_payloads(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>)
    -> Result<CanonicalPayloadConvergenceReport, CanonicalPayloadConvergenceError> {
    require_schema_upgrade_admission(admission)?;
    let mut report = CanonicalPayloadConvergenceReport::default();
    let kit_id = FactCanonicalValueStore::schema_declaration().kit_id.clone();
    if storage.current_schema_version_for(&kit_id).map_err(failure)? == 0 {
        return Ok(report);
    }
    let rows = storage.row_store();
    // Offset paging over a fixed order: a rewrite never changes a row's fact
    // id, and every row, whatever its id, moves the page forward.
    let mut offset = 0;
    loop {
        let page = rows.query(CANONICAL, None, &[OrderClause::ascending(Column::new(CANONICAL, "fact_id"))],
            Some(PAGE_SIZE), Some(offset)).map_err(failure)?;
        offset += page.len();
        for row in &page {
            report.examined += 1;
            let Some(TypedValue::Text(fact_id)) = row.get("fact_id") else { report.unreadable += 1; continue };
            match converted(row) {
                Some(Row::Current) => report.current += 1,
                None => report.unreadable += 1,
                Some(Row::Rewrite(value)) => {
                    FactCanonicalValueStore::insert(rows.as_ref(), fact_id, &value).map_err(failure)?;
                    report.rewritten += 1;
                }
            }
        }
        if page.len() < PAGE_SIZE {
            return Ok(report);
        }
    }
}

enum Row { Current, Rewrite(Box<KGFactCanonicalValue>) }

/// `None` for a row left unchanged and counted unreadable.
fn converted(row: &StorageRow) -> Option<Row> {
    // SQLite reports JSON's physical BLOB storage on a reopened estate.
    let bytes = match row.get("canonical_payload") {
        Some(TypedValue::Json(bytes) | TypedValue::Blob(bytes)) => bytes,
        _ => return None,
    };
    if FactCanonicalValueStore::decode_payload(bytes).is_some() { return Some(Row::Current); }
    let value = FactCanonicalValueStore::earlier_rust_payload_value(bytes)?;
    FactCanonicalValueStore::identity_columns_match(&row.values, &value).then(|| Row::Rewrite(Box::new(value)))
}
