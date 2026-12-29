//! Last-written attestation of the provider generation token, used by provider
//! reconciliation. This is ordinary derived-index state.

use crate::error::CorpusKitError;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{
    Column, ColumnDeclaration, SchemaDeclaration, Storage, StoragePredicate, TableDeclaration,
    TypedValue,
};
use std::collections::BTreeMap;
use std::sync::Arc;

pub struct CorpusProviderConfigurationStore {
    storage: Arc<dyn Storage>,
}

impl CorpusProviderConfigurationStore {
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(
            "CorpusKitProviderConfiguration",
            1,
            vec![TableDeclaration::new(
                "corpus_provider_configuration",
                vec![
                    ColumnDeclaration::int("singleton_id"),
                    ColumnDeclaration::text("generation_token"),
                    ColumnDeclaration::timestamp("updated_at"),
                ],
                vec!["singleton_id".to_string()],
            )],
        )
    }

    pub fn new(storage: Arc<dyn Storage>) -> Self {
        Self { storage }
    }

    pub fn generation_token(&self) -> Result<Option<String>, CorpusKitError> {
        self.generation_token_from(&self.storage.row_store())
    }

    /// Read the generation token through the caller's rows, returning None for missing or non-text values.
    pub(crate) fn generation_token_from(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<Option<String>, CorpusKitError> {
        let rows = rows.query(
            "corpus_provider_configuration",
            Some(&StoragePredicate::Eq(
                Column::new("corpus_provider_configuration", "singleton_id"),
                TypedValue::Int(1),
            )),
            &[],
            Some(1),
            None,
        )
        .map_err(|e| store_unavailable("provider configuration read", e))?;
        Ok(rows
            .first()
            .and_then(|row| match row.get("generation_token") {
                Some(TypedValue::Text(token)) => Some(token.clone()),
                _ => None,
            }))
    }

    pub fn mark_current(&self, token: &str, now_millis: i64) -> Result<(), CorpusKitError> {
        self.mark_current_into(token, now_millis, &self.storage.row_store())
    }

    /// Write the generation token and caller-supplied instant through the caller's rows.
    pub(crate) fn mark_current_into(
        &self,
        token: &str,
        now_millis: i64,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        let mut values = BTreeMap::new();
        values.insert("singleton_id".into(), TypedValue::Int(1));
        values.insert(
            "generation_token".into(),
            TypedValue::Text(token.to_string()),
        );
        values.insert("updated_at".into(), TypedValue::Timestamp(now_millis));
        rows.upsert(
            "corpus_provider_configuration",
            values,
            &["singleton_id".to_string()],
        )
        .map_err(|e| store_unavailable("provider configuration mark current", e))?;
        Ok(())
    }

    pub fn invalidate(&self) -> Result<(), CorpusKitError> {
        self.invalidate_into(&self.storage.row_store())
    }

    /// Delete the generation token through the caller's rows.
    pub(crate) fn invalidate_into(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        rows.delete("corpus_provider_configuration", &StoragePredicate::IsTrue)
            .map_err(|e| store_unavailable("provider configuration invalidate", e))?;
        Ok(())
    }
}
