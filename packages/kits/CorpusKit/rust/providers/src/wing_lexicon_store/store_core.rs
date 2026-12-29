//! `WingLexiconStore`'s constructor, model id, payload declaration, counts-row
//! read and save, and the admission and pair-count rules.

use corpus_kit::corpus_provider_counts_store::{CorpusProviderCountsStore, PersistedCounts};
use corpus_kit::tokenizer::default_keyword_tokens;
use corpus_kit::{ProviderScopeKind, ScopedModelID};
use persistence_kit::{ColumnDeclaration, SchemaDeclaration, Storage, TableDeclaration};
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use super::checkpoint::{decode_checkpoint, Checkpoint};
use super::support::{storage_error, TABLE, VERSION};
use super::{WingLexiconDocument, WingLexiconError, WingLexiconStore};

impl WingLexiconStore {
    /// Opens the payload declaration on this store's storage instance before a
    /// payload row is touched, until one open succeeds. `open_existing` creates
    /// nothing: the table is GeniusLocusKit's to create, so a refusal (absent or
    /// incomplete table) becomes `WingLexiconError::Unavailable`. The check and
    /// the set are not one atomic step, so concurrent first callers may each run
    /// the open; it is idempotent.
    pub(super) fn open_payload_declaration(&self) -> Result<(), WingLexiconError> {
        if self.payload_declared.get().is_some() { return Ok(()); }
        self.storage.open_existing(&Self::payload_schema_declaration())
            .map_err(|_| WingLexiconError::Unavailable)?;
        let _ = self.payload_declared.set(());
        Ok(())
    }
    pub fn payload_schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new("CorpusKitWingLexicon", 1, vec![TableDeclaration::new(TABLE, vec![
            ColumnDeclaration::text("model_id"), ColumnDeclaration::text("generation"),
            ColumnDeclaration::text("term"), ColumnDeclaration::blob("payload"),
        ], vec!["model_id".into(), "generation".into(), "term".into()])])
    }
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        Self { counts: CorpusProviderCountsStore::new(storage.clone()), storage, payload_declared: OnceLock::new() }
    }
    pub fn model_id(wing_id: &str) -> Result<String, WingLexiconError> {
        let raw = format!("ppmi-v1/{}", wing_id.to_lowercase());
        ScopedModelID::parse(&raw, ProviderScopeKind::Wing).map_err(|_| WingLexiconError::InvalidWingID)?;
        Ok(raw)
    }
    pub(super) fn current(&self, model_id: &str) -> Result<(Checkpoint, Option<PersistedCounts>), WingLexiconError> {
        let row = self.counts.load(model_id, VERSION).map_err(storage_error)?;
        let state = match &row {
            Some(row) => decode_checkpoint(&row.counts).map_err(|_| WingLexiconError::CorruptPayload)?,
            None => Checkpoint::default(),
        };
        Ok((state, row))
    }
    pub(super) fn save(&self, state: &Checkpoint, model_id: &str, covered: usize, now_millis: i64,
            rows: &Arc<dyn persistence_kit::RowStore>) -> Result<(), WingLexiconError> {
        let row = PersistedCounts { model_id: model_id.into(), model_version: VERSION.into(),
            counts: serde_json::to_vec(state).map_err(storage_error)?, document_count: covered,
            vocab_size: state.pairs.len(), updated_at_millis: now_millis };
        self.counts.upsert_into(&row, rows).map_err(storage_error)
    }
    /// The state is the low six bits; higher bits do not affect admission.
    pub(super) fn admitted(doc: &WingLexiconDocument) -> bool {
        !doc.id.is_empty() && !doc.digest.is_empty() && (doc.raw_state & 0x3f) <= 3
            && (doc.raw_sensitivity == 0 || doc.raw_sensitivity == 16)
    }
    pub(super) fn add_pairs(docs: &[WingLexiconDocument], pairs: &mut BTreeMap<String, BTreeMap<String, u64>>) -> Result<(), WingLexiconError> {
        let mut events = 0usize;
        for doc in docs {
            let tokens = default_keyword_tokens(&doc.text);
            let n = tokens.len();
            let cost = if n < 5 { n.checked_mul(n.saturating_sub(1)) }
                else { n.checked_mul(8).and_then(|v|v.checked_sub(20)) }.ok_or(WingLexiconError::WorkLimit)?;
            events = events.checked_add(cost).ok_or(WingLexiconError::WorkLimit)?;
            if events > 1_000_000 {return Err(WingLexiconError::WorkLimit);}
            for center in 0..tokens.len() {
                for context in center.saturating_sub(4)..tokens.len().min(center + 5) {
                    if context == center { continue; }
                    let count = pairs.entry(tokens[center].clone()).or_default().entry(tokens[context].clone()).or_default();
                    *count = count.checked_add(1).ok_or(WingLexiconError::WorkLimit)?;
                }
            }
        }
        Ok(())
    }
}
