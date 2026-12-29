use std::{collections::BTreeMap, sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}}};
use fact_extraction_kit::{CanonicalFactInput, CanonicalFactModality, CanonicalFactNormalizer,
    CanonicalFactPolarity, FactAssertionKind, FactCandidate, FactExtractionError,
    FactExtractionRequest, FactExtractionResponse, FactExtractor, FactExtractorKind,
    FactExtractorModelSpec, FactShapeCapability, FactShapeCatalog, FactShapeCoverage,
    ShapedFactCandidate, ShapedFactExtractor, ShapedFactOutcome, ShapedFactRequest, ShapedFactResult};
use persistence_kit::*;

pub(super) const TEXT: &str = "Jack's birthday is June 20.";
pub(super) struct BirthdayExtractor { spec: FactExtractorModelSpec, confidence: f64 }
impl BirthdayExtractor {
    pub(super) fn new(model: &str, confidence: f64) -> Self { Self { spec: FactExtractorModelSpec {
        provider_id: "receiver-gate".into(), model_id: model.into(), model_version: "1".into(),
        schema_version: "canonical-facts-v1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 12_000, maximum_facts_per_source: 8 }, confidence } }
}
impl FactExtractor for BirthdayExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
    fn as_shaped(&self) -> Option<&dyn ShapedFactExtractor> { Some(self) }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        let candidates = if request.source_text == TEXT { vec![FactCandidate {
            source_attribution_proof: None, subject: "Jack".into(), predicate: "birthday_on".into(),
            object: "June 20".into(), evidence_quote: request.source_text.clone(), confidence: self.confidence,
            assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![] }] } else { vec![] };
        Ok(FactExtractionResponse { source_digest: request.source_digest.clone(), provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(), model_version: self.spec.model_version.clone(),
            schema_version: self.spec.schema_version.clone(), candidates })
    }
}
impl ShapedFactExtractor for BirthdayExtractor {
    fn shape_capabilities(&self) -> Vec<FactShapeCapability> { vec![FactShapeCapability {
        shape_ids: FactShapeCatalog::SHAPES.iter().map(|s| s.id.into()).collect(), languages: vec!["en".into()],
        text_only: true, maximum_input_tokens: 1024, supported_assertion_kinds: vec![FactAssertionKind::Asserted],
        template_adapter_id: "receiver-gate".into() }] }
    fn extract_shaped(&self, request: &ShapedFactRequest) -> Result<ShapedFactResult, FactExtractionError> {
        let response = self.extract(&request.request)?;
        let canonical_candidates = response.candidates.iter().map(|candidate| ShapedFactCandidate {
            candidate: candidate.clone(), canonical_value: CanonicalFactNormalizer::normalize(CanonicalFactInput {
                candidate, polarity: CanonicalFactPolarity::Positive, modality: CanonicalFactModality::Factual,
                attribution: None }).unwrap(), judge_source: Default::default() }).collect();
        let outcome = if response.candidates.is_empty() { ShapedFactOutcome::CompleteEmpty } else { ShapedFactOutcome::CompleteWithResults };
        Ok(ShapedFactResult { response, canonical_candidates, coverage: FactShapeCoverage {
            requested_shape_ids: request.shape_ids.clone(), covered_spans_by_shape: request.shape_ids.iter().map(|id|
                (id.clone(), request.request.eligible_source_spans.clone())).collect(), unsupported_shape_ids: vec![],
            unattempted_shape_ids: vec![], complete: true }, rejected_reasons: vec![], outcome, stop_reason: None })
    }
}

struct FaultRowStore { inner: Arc<dyn RowStore>, fail: Arc<AtomicBool>, drawer_reads: Arc<AtomicUsize> }
impl RowStore for FaultRowStore {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.inner.insert(t, v) }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> { self.inner.upsert(t, v, c) }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> { self.inner.update(t, v, p) }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.inner.delete(t, p) }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> { self.inner.count(t, p) }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, s: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        // The first transactional drawer read builds the Locus guard; the second is GLK's acceptance closure.
        if t == "drawers" && self.fail.load(Ordering::SeqCst) && self.drawer_reads.fetch_add(1, Ordering::SeqCst) == 1 {
            return Err(StorageError::InvalidQuery { detail: "injected acceptance closure drawers read".into() });
        }
        self.inner.query(t, p, o, l, s)
    }
}
struct FaultTransaction<'a> { inner: &'a dyn StorageTransaction, fail: Arc<AtomicBool>, drawer_reads: Arc<AtomicUsize> }
impl StorageTransaction for FaultTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(FaultRowStore { inner: self.inner.row_store(), fail: self.fail.clone(), drawer_reads: self.drawer_reads.clone() }) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
}
pub(super) struct FaultStorage { pub inner: Arc<dyn Storage>, pub fail: Arc<AtomicBool> }
impl Storage for FaultStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, s: &persistence_kit::schema::SchemaDeclaration) -> StorageResult<()> { self.inner.open(s) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn migrate(&self, s: &persistence_kit::schema::SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(s) }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit) }
    fn schema_ledger_version_for(&self, kit: &str) -> StorageResult<SchemaLedgerVersion> { self.inner.schema_ledger_version_for(kit) }
    fn open_existing(&self, s: &persistence_kit::schema::SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(s) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, &mut |inner| block(&FaultTransaction {
            inner, fail: self.fail.clone(), drawer_reads: Arc::new(AtomicUsize::new(0)),
        }))
    }
}
