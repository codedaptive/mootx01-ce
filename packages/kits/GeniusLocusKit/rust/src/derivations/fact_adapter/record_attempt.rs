//! `FactDerivationAdapter` attempt records: the duty's per-chunk partial results.

use fact_extraction_kit::{FactExtractionOutcome, FactExtractorModelSpec};
use locus_kit::drawer::Drawer;
use std::collections::BTreeMap;

use crate::derivations::{DerivationCoverage, DerivationOutcome, DerivationResult, DerivationStore, SourceByteRange};
use super::FactDerivationAdapter;

impl FactDerivationAdapter {
    pub fn record_attempt(estate_id: &str, source: &Drawer, recipe_id: &str,
        spec: &FactExtractorModelSpec, outcome: FactExtractionOutcome, processed_end_utf8_byte: usize,
        reason: &str, derivations: &DerivationStore, now: i64) -> Result<(), String> {
        Self::record_attempt_for(estate_id, source, recipe_id, spec, outcome, processed_end_utf8_byte, reason, derivations, now, false)
    }
    pub(crate) fn record_typed_attempt(estate_id: &str, source: &Drawer, recipe_id: &str,
        spec: &FactExtractorModelSpec, outcome: FactExtractionOutcome, processed_end_utf8_byte: usize,
        reason: &str, derivations: &DerivationStore, now: i64) -> Result<(), String> {
        Self::record_attempt_for(estate_id, source, recipe_id, spec, outcome, processed_end_utf8_byte, reason, derivations, now, true)
    }
    /// Stages the duty's attempt record for one chunk: no artifact, coverage
    /// not complete, covering the bytes processed so far. A chunk that
    /// finished inference (a complete outcome) is recorded as partial: the
    /// source is complete only once a publication is accepted, and fact
    /// coverage reads these records when none is.
    fn record_attempt_for(estate_id: &str, source: &Drawer, recipe_id: &str,
        spec: &FactExtractorModelSpec, outcome: FactExtractionOutcome,
        processed_end_utf8_byte: usize, reason: &str, derivations: &DerivationStore,
        now: i64, typed: bool) -> Result<(), String> {
        let mapped = match Self::outcome(outcome) {
            DerivationOutcome::CompleteWithResults | DerivationOutcome::CompleteEmpty => DerivationOutcome::Partial,
            other => other,
        };
        let end = processed_end_utf8_byte.min(source.content.len());
        let shapes: Vec<String> = if typed { fact_extraction_kit::FactShapeCatalog::SHAPES.iter().map(|s|s.id.into()).collect() } else { vec![Self::SHAPE_ID.into()] };
        let covered = if end > 0 { shapes.iter().map(|id|(id.clone(),vec![SourceByteRange::new(0,end as i64)])).collect() } else { BTreeMap::new() };
        let omitted = if end < source.content.len() { vec![SourceByteRange::new(end as i64,source.content.len() as i64)] } else { vec![] };
        let work = if typed { Self::typed_work_key(estate_id,source) } else { Self::work_key(estate_id,source) };
        let result = DerivationResult::new(work,"local",
            format!("{}@{}",spec.model_id,spec.model_version),recipe_id,Self::quality_profile_id(spec),
            mapped,DerivationCoverage::new(shapes,covered,omitted,false,Some(reason.into())),vec![],now)
            .map_err(|error|error.to_string())?;
        derivations.stage(&result).map_err(|error|error.to_string())
    }
}
