//! Stubs the registries test registers: each satisfies its trait and the
//! registration's checks, and is never asked for real work.

use std::collections::{BTreeMap, BTreeSet};

use corpus_kit::encoder::{
    CrossEncoderProfile, EncoderError, EncoderModelSpec, PairScorer, Pooling, SpanEncoder,
};
use fact_extraction_kit::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorKind, FactExtractorModelSpec, FactQualificationRequest, FactQualificationResult,
    FactQualifier,
};
use genius_locus_kit::lattice_suggestion_adapter::LatticeScorePolicy;
use lattice_lib::lattice_scoring::{
    LatticeLabel, LatticeLabelCatalog, LatticeScoreRequest, LatticeScoreResult, LatticeScorer,
};

/// A 4-dimension encoder: every text maps to one axis.
pub(super) struct StubSpanEncoder(pub(super) EncoderModelSpec);
impl StubSpanEncoder {
    pub(super) fn new() -> Self {
        StubSpanEncoder(EncoderModelSpec {
            model_id: "close-completeness-encoder".to_string(),
            model_version: "v1".to_string(),
            dim: 4,
            query_prefix: String::new(),
            doc_prefix: String::new(),
            pooling: Pooling::Mean,
            tokenizer_hash: "stub".to_string(),
            window_words: 4,
            overlap_divisor: 2,
            max_spans: 4,
            max_sequence: 256,
        })
    }
}
impl SpanEncoder for StubSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.0
    }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(vec![1.0, 0.0, 0.0, 0.0])
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0, 0.0, 0.0, 0.0]).collect())
    }
}

pub(super) struct StubPairScorer(pub(super) CrossEncoderProfile);
impl PairScorer for StubPairScorer {
    fn profile(&self) -> &CrossEncoderProfile {
        &self.0
    }
    fn backend(&self) -> &str {
        "stub"
    }
    fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        Ok(vec![0.0; spans.len()])
    }
}

pub(super) struct StubFactExtractor(pub(super) FactExtractorModelSpec);
impl StubFactExtractor {
    pub(super) fn new() -> Self {
        StubFactExtractor(FactExtractorModelSpec {
            provider_id: "fixture".into(),
            model_id: "fixture".into(),
            model_version: "1".into(),
            schema_version: "kgfact-extraction-v1".into(),
            extractor_kind: FactExtractorKind::SpecializedModel,
            maximum_input_characters: 16000,
            maximum_facts_per_source: 8,
        })
    }
}
impl FactExtractor for StubFactExtractor {
    fn spec(&self) -> &FactExtractorModelSpec {
        &self.0
    }
    fn extract(&self, _request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        Err(FactExtractionError::Unavailable("stub".into()))
    }
}

pub(super) struct StubQualifier;
impl FactQualifier for StubQualifier {
    fn package_id(&self) -> &str {
        "close-completeness-qualifier"
    }
    fn provider_recipe_id(&self) -> &str {
        "close-completeness-recipe"
    }
    fn task_recipe_id(&self) -> &str {
        "close-completeness-task"
    }
    fn qualify(&self, _request: &FactQualificationRequest) -> Result<FactQualificationResult, FactExtractionError> {
        Err(FactExtractionError::Unavailable("stub".into()))
    }
}

pub(super) struct StubLatticeScorer;
impl LatticeScorer for StubLatticeScorer {
    fn package_id(&self) -> &str {
        "close-completeness-classifier"
    }
    fn provider_recipe_id(&self) -> &str {
        "filing-recipe-v1"
    }
    fn policy_profile_id(&self) -> &str {
        "qualified-filing-en-v1"
    }
    fn supported_languages(&self) -> BTreeSet<String> {
        BTreeSet::from(["en".into()])
    }
    fn label_limit(&self) -> usize {
        14
    }
    fn input_limit(&self) -> usize {
        4096
    }
    fn score(&self, _request: &LatticeScoreRequest) -> Result<LatticeScoreResult, String> {
        Err("stub".into())
    }
}

pub(super) fn lattice_catalog() -> LatticeLabelCatalog {
    LatticeLabelCatalog::new("close-completeness-catalog", &"a".repeat(64), "en", 1, vec![
        LatticeLabel::new("500", "fdc:500", "Science", vec!["000".into(), "500".into()]),
    ])
}

pub(super) fn lattice_policy() -> LatticeScorePolicy {
    LatticeScorePolicy {
        catalog_id: lattice_catalog().catalog_id,
        policy_revision: "filing-v1".into(),
        quality_ranks: BTreeMap::from([("qualified-filing-en-v1".into(), 1)]),
        minimum_score_by_profile: BTreeMap::from([("qualified-filing-en-v1".into(), 0.85)]),
    }
}
