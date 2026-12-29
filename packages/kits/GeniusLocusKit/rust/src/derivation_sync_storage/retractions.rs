// derivation_sync_storage/retractions.rs — the DerivationSyncStorage retraction scan: body-free deletes
// for derived rows their source no longer permits.

use super::sync_helpers::{equals, failure, text, tombstone};
use super::{DerivationSyncStorage, DERIVED_TABLES};
use convergence_kit::outbound_authorization::OutboundSyncAuthorizing;
use convergence_kit::types::SyncResult;
use persistence_kit::*;

impl DerivationSyncStorage {
    /// Emits body-free deletes for derived rows no longer permitted by their source.
    /// A scan can emit partial results before returning an error; repeated deletes are idempotent.
    pub fn retractions(&self, table: &str, source_id: &str, mut emit: impl FnMut(TableChange)) -> SyncResult<()> {
        if !DERIVED_TABLES.contains(&table) { return Ok(()); }
        if ["derivation_result_parts","fact_derivation_bindings","kg_fact_canonical_values"].contains(&table) {
            let canonical = table == "kg_fact_canonical_values";
            let parents = if canonical { "kg_facts" } else { "derivation_results" };
            let source_column = if canonical { "sourceDrawerID" } else { "source_id" };
            self.scan(parents,equals(parents,source_column,source_id),|parent| {
                if let Some(id) = text(&parent.values,"id") {
                    let column = if canonical { "fact_id" } else { "result_id" };
                    self.retract_rows(table,equals(table,column,&id),&mut emit)?;
                }
                Ok(())
            })
        } else {
            let column = if table == "kg_facts" { "sourceDrawerID" } else { "source_id" };
            self.retract_rows(table,equals(table,column,source_id),&mut emit)
        }
    }
    fn retract_rows(&self,table:&str,predicate:StoragePredicate,emit:&mut impl FnMut(TableChange))->SyncResult<()> {
        let key = if table == "kg_fact_canonical_values" { "fact_id" } else { "id" };
        self.scan(table,predicate,|row| {
            if !self.permits_outbound(table,&row.values)? {
                if let Some(id) = text(&row.values,key).and_then(|id|uuid::Uuid::parse_str(&id).ok()) {
                    emit(tombstone(table,id,ChangeOrigin::Local));
                }
            }
            Ok(())
        })
    }
    fn scan(&self,table:&str,predicate:StoragePredicate,mut visit:impl FnMut(StorageRow)->SyncResult<()>)->SyncResult<()> {
        let key = if table == "kg_fact_canonical_values" { "fact_id" } else { "id" };
        let mut after: Option<String> = None;
        loop {
            let page = match &after {
                Some(id) => StoragePredicate::And(vec![predicate.clone(),StoragePredicate::Gt(Column::new(table,key),TypedValue::Text(id.clone()))]),
                None => predicate.clone(),
            };
            let rows = self.inner.base.row_store().query(table,Some(&page),
                &[OrderClause::ascending(Column::new(table,key))],Some(128),None).map_err(failure)?;
            let next = rows.last().and_then(|row|text(&row.values,key));
            let count = rows.len();
            for row in rows { visit(row)?; }
            if count < 128 || next.is_none() || next == after { return Ok(()) }
            after = next;
        }
    }

}
