// derivation_sync_storage/source_id.rs — the DerivationSyncStorage source-drawer lookup a derived
// row names, table by table.

use super::sync_helpers::{text, validated_result_source};
use super::DerivationSyncStorage;
use persistence_kit::*;
use std::collections::BTreeMap;

impl DerivationSyncStorage {
    fn row(&self, rows: &dyn RowStore, table: &str, column: &str, value: &str) -> StorageResult<Option<StorageRow>> {
        rows.query(table,
            Some(&StoragePredicate::Eq(Column::new(table,column),TypedValue::Text(value.into()))),
            &[],Some(1),None).map(|v| v.into_iter().next())
    }
    fn result_source(&self, rows: &dyn RowStore, id: &str) -> StorageResult<Option<String>> {
        Ok(self.row(rows,"derivation_results","id",id)?.and_then(|r| validated_result_source(&r.values)))
    }
    pub(super) fn source_id(&self, rows: &dyn RowStore, table: &str, values: &BTreeMap<String,TypedValue>) -> StorageResult<Option<String>> {
        Ok(match table {
            "drawers" => text(values,"id"),
            "kg_facts" => text(values,"sourceDrawerID"),
            "derivation_results" => validated_result_source(values),
            "derivation_result_parts" => match text(values,"result_id") {
                Some(id) => self.result_source(rows,&id)?, None => None },
            "fact_derivation_bindings" => {
                let (Some(result),Some(fact)) = (text(values,"result_id"),text(values,"id")) else { return Ok(None) };
                let Some(source) = self.result_source(rows,&result)? else { return Ok(None) };
                match self.row(rows,"kg_facts","id",&fact)? {
                    Some(fact) if text(&fact.values,"sourceDrawerID").as_ref() == Some(&source) => Some(source),
                    _ => None,
                }
            },
            "kg_fact_canonical_values" => match text(values,"fact_id") {
                Some(id) => self.row(rows,"kg_facts","id",&id)?.and_then(|r|text(&r.values,"sourceDrawerID")), None => None },
            "derivation_work_claims" => text(values,"source_id"),
            _ => None,
        })
    }
}
