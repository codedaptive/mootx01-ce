//! `WingLexiconStore::rebuild`: the PPMI generation over a whole cohort.

use corpus_kit::corpus_provider_counts_store::PersistedCountsReference;
use persistence_kit::{Column, IsolationLevel, StoragePredicate, TypedValue};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use substrate_ml::ppmi::{self, DirectedPairCount, PPMIRequest};

use super::checkpoint::Checkpoint;
use super::support::{storage_error, timestamp_millis, transaction_error, TABLE, VERSION};
use super::{WingLexiconBuildReport, WingLexiconDocument, WingLexiconError, WingLexiconStore};

impl WingLexiconStore {
    pub fn rebuild<F>(&self, wing_id: &str, membership_revision: &str, cohort: &[WingLexiconDocument],
                      now_secs: i64, max_documents: usize, still_current: F) -> Result<WingLexiconBuildReport, WingLexiconError>
    where F: Fn() -> Result<bool, WingLexiconError> {
        let model_id = Self::model_id(wing_id)?;
        let now_millis = timestamp_millis(now_secs)?;
        let (prior, _) = self.current(&model_id)?;
        if membership_revision.is_empty() || max_documents < 3 || cohort.len() < 3 || cohort.len() > max_documents
            || cohort.iter().any(|d| !Self::admitted(d))
            || cohort.iter().map(|d| &d.id).collect::<BTreeSet<_>>().len() != cohort.len() { return Err(WingLexiconError::InvalidCohort); }
        if !still_current()? { return Err(WingLexiconError::ChangedCohort); }
        let references = self.counts.references(&model_id, VERSION).map_err(storage_error)?;
        let identities: BTreeMap<_, _> = cohort.iter().map(|d| (&d.id, d)).collect();
        let folded = !matches!(prior.reason.as_deref(), Some("revisedSource" | "workLimit")) && references.len() == cohort.len() && references.iter().all(|r|
            identities.get(&r.content_id).is_some_and(|d| d.revision == r.revision && d.digest == r.digest));
        let mut pairs = if folded { prior.pairs.clone() } else { BTreeMap::new() };
        if !folded { Self::add_pairs(cohort, &mut pairs)?; }
        let counts = pairs.iter().flat_map(|(source, contexts)| contexts.iter().map(move |(context, count)|
            DirectedPairCount { source_term_id: source.clone(), context_term_id: context.clone(), count: *count })).collect();
        let mut request = PPMIRequest::new(counts); request.work_limit = 2_000_000;
        let ppmi = ppmi::neighbours(&request).map_err(|_| WingLexiconError::WorkLimit)?;
        if !ppmi.completed { return Err(WingLexiconError::WorkLimit); }
        let mut hash = Sha256::new();
        let mut ordered = cohort.to_vec(); ordered.sort_by(|a,b| a.id.cmp(&b.id));
        let records = ordered.iter().map(|d| format!("{}\0{}\0{}", d.id, d.revision, d.digest)).collect::<Vec<_>>().join("\n");
        hash.update(format!("ppmi-v1\n{}\n{membership_revision}\n{records}", wing_id.to_lowercase()));
        let generation = format!("{:x}", hash.finalize());
        let payloads: Vec<(String, Vec<u8>)> = ppmi.neighbours.iter().map(|(term, neighbours)| {
            let mut bytes = b"WLX1".to_vec(); bytes.push(neighbours.len() as u8);
            for neighbour in neighbours {
                let term_bytes = neighbour.term_id.as_bytes();
                if term_bytes.len() > u16::MAX as usize { return Err(WingLexiconError::CorruptPayload); }
                bytes.extend_from_slice(&(term_bytes.len() as u16).to_be_bytes()); bytes.extend_from_slice(term_bytes);
                let score = ppmi::encode(neighbour.score).map_err(|_| WingLexiconError::CorruptPayload)?;
                bytes.extend_from_slice(&(score as u16).to_be_bytes());
            }
            Ok((term.clone(), bytes))
        }).collect::<Result<_, WingLexiconError>>()?;
        if !still_current()? { return Err(WingLexiconError::ChangedCohort); }
        let next = Checkpoint { generation: Some(generation.clone()), membership_revision: membership_revision.into(),
            dirty: false, reason: None, pairs };
        self.open_payload_declaration()?;
        let mut block = |tx: &dyn persistence_kit::StorageTransaction| {
            if !still_current().map_err(transaction_error)? { return Err(transaction_error(WingLexiconError::ChangedCohort)); }
            let rows = tx.row_store();
            rows.delete(TABLE, &StoragePredicate::Eq(Column::new(TABLE, "model_id"), TypedValue::Text(model_id.clone())))?;
            for (term, payload) in &payloads {
                let values = BTreeMap::from([("model_id".into(), TypedValue::Text(model_id.clone())),
                    ("generation".into(), TypedValue::Text(generation.clone())),
                    ("term".into(), TypedValue::Text(term.clone())), ("payload".into(), TypedValue::Blob(payload.clone()))]);
                rows.upsert(TABLE, values, &["model_id".into(), "generation".into(), "term".into()])?;
            }
            rows.delete("corpus_provider_count_references", &StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new("corpus_provider_count_references", "model_id"), TypedValue::Text(model_id.clone())),
                StoragePredicate::Eq(Column::new("corpus_provider_count_references", "model_version"), TypedValue::Text(VERSION.into()))]))?;
            for doc in &ordered {
                self.counts.upsert_reference_into(&PersistedCountsReference { model_id: model_id.clone(), model_version: VERSION.into(),
                    content_id: doc.id.clone(), revision: doc.revision, digest: doc.digest.clone(), updated_at_millis: now_millis,
                    flags: 0, growth_term_digests: vec![] }, &rows).map_err(transaction_error)?;
            }
            self.save(&next, &model_id, cohort.len(), now_millis, &rows).map_err(transaction_error)
        };
        self.storage.transaction(IsolationLevel::Serializable, &mut block).map_err(storage_error)?;
        Ok(WingLexiconBuildReport { wing_id: wing_id.into(), old_generation: prior.generation,
            new_generation: Some(generation), covered: cohort.len(), completed: true, reason: None })
    }
}
