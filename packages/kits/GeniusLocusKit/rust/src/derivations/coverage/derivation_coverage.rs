// derivation_coverage.rs: what a derivation result covers, and the scope rules read from its reason.

use std::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};

use super::{DerivationOutcome, SourceByteRange};

/// Part of a received type (the envelope and the `qualified-routing-v3:`
/// reason body): `covered_ranges_by_shape` is a dictionary position, and a
/// field added here is classified in `received_json` (`dictionary_positions`,
/// `identifier_positions`, `integer_positions`, `text_positions`,
/// `number_positions`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DerivationCoverage {
    pub requested_shape_ids: Vec<String>,
    pub covered_ranges_by_shape: BTreeMap<String, Vec<SourceByteRange>>,
    pub omitted_ranges: Vec<SourceByteRange>,
    pub complete: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl DerivationCoverage {
    pub fn new(requested_shape_ids: Vec<String>, covered_ranges_by_shape: BTreeMap<String, Vec<SourceByteRange>>,
        omitted_ranges: Vec<SourceByteRange>, complete: bool, reason: Option<String>) -> Self {
        Self { requested_shape_ids, covered_ranges_by_shape, omitted_ranges, complete, reason }
    }

    pub fn validates(&self, source_utf8_byte_count: usize, outcome: DerivationOutcome) -> bool {
        if self.requested_shape_ids.is_empty() || self.requested_shape_ids.iter().any(String::is_empty) { return false; }
        let requested: BTreeSet<_> = self.requested_shape_ids.iter().collect();
        if !self.covered_ranges_by_shape.keys().all(|key| requested.contains(key)) { return false; }
        let valid = |range: &SourceByteRange| range.start >= 0 && range.end >= range.start
            && usize::try_from(range.end).is_ok_and(|end| end <= source_utf8_byte_count);
        if !self.covered_ranges_by_shape.values().flatten().chain(self.omitted_ranges.iter()).all(valid) { return false; }
        let successful = matches!(outcome, DerivationOutcome::CompleteWithResults | DerivationOutcome::CompleteEmpty | DerivationOutcome::FilteredNegative);
        if self.complete != successful { return false; }
        if !self.complete { return true; }
        if !self.omitted_ranges.is_empty() { return false; }
        requested.into_iter().all(|shape| Self::union(self.covered_ranges_by_shape.get(shape).cloned().unwrap_or_default())
            == vec![SourceByteRange::new(0, source_utf8_byte_count as i64)])
    }

    /// A completed negative decision for a declared subset of shapes in one
    /// source chunk. This is not whole-source extraction completion.
    pub fn qualification_scope(&self, source_bytes: usize) -> Option<SourceByteRange> {
        let body = self.reason.as_deref()?.strip_prefix("qualification-scope-v1:")?;
        let (start, end) = body.split_once(':')?;
        // Canonical numbers only, as the exclusion grammar reads them, so one
        // chunk decision has one byte form.
        let scope = SourceByteRange::new(crate::derivations::exclusion_reason::uint(start)?, crate::derivations::exclusion_reason::uint(end)?);
        if !self.complete || scope.start < 0 || scope.end <= scope.start || scope.end > source_bytes as i64 {
            return None;
        }
        let shapes: BTreeSet<_> = self.requested_shape_ids.iter().map(String::as_str).collect();
        let catalog: BTreeSet<_> = fact_extraction_kit::FactShapeCatalog::SHAPES.iter().map(|s| s.id).collect();
        if shapes.is_empty() || shapes.len() != self.requested_shape_ids.len() || !shapes.is_subset(&catalog)
            || self.covered_ranges_by_shape.len() != shapes.len()
            || !shapes.iter().all(|s| self.covered_ranges_by_shape.get(*s) == Some(&vec![scope.clone()])) {
            return None;
        }
        let mut omitted = Vec::new();
        if scope.start > 0 { omitted.push(SourceByteRange::new(0, scope.start)); }
        if scope.end < source_bytes as i64 { omitted.push(SourceByteRange::new(scope.end, source_bytes as i64)); }
        if self.omitted_ranges != omitted { return None; }
        Some(scope)
    }

    /// Derive a chunk work policy from an already trusted base classifier
    /// policy. Receivers configure the base once, never one policy per chunk.
    pub fn scoped_qualification_policy_revision(&self, base_policy: &str) -> Option<String> {
        let source_bytes=self.covered_ranges_by_shape.values().flatten().chain(self.omitted_ranges.iter())
            .map(|range|range.end).max()?;
        let scope=self.qualification_scope(usize::try_from(source_bytes).ok()?)?;
        let mut shapes=self.requested_shape_ids.clone();shapes.sort();
        Some(crate::derivations::DerivationIdentity::content_digest(&format!("{}|qualification-scope-v1|{}:{}|{}",
            base_policy,scope.start,scope.end,shapes.join(","))))
    }

    /// A bounded routing decision, including an empty template selection. It
    /// never asserts that any canonical fact shape is absent.
    pub fn template_selection_scope(&self, source_bytes: usize) -> Option<SourceByteRange> {
        let body=self.reason.as_deref()?.strip_prefix("template-selection-v1:")?;
        let (catalog,ids,scope):(String,Vec<String>,SourceByteRange)=crate::derivations::received_json::from_slice(body.as_bytes()).ok()?;
        if catalog.is_empty() || ids.iter().any(String::is_empty)
            || ids.windows(2).any(|v|v[0]>=v[1]) {return None;}
        let mut bounded=self.clone();
        bounded.reason=Some(format!("qualification-scope-v1:{}:{}",scope.start,scope.end));
        bounded.qualification_scope(source_bytes)
    }
    pub fn template_selection_policy_revision(&self, base_policy:&str)->Option<String> {
        let bytes=self.covered_ranges_by_shape.values().flatten().chain(self.omitted_ranges.iter()).map(|r|r.end).max()?;
        self.template_selection_scope(usize::try_from(bytes).ok()?)?;
        Some(crate::derivations::DerivationIdentity::content_digest(&format!("{}|{}",base_policy,self.reason.as_deref()?)))
    }

    pub(crate) fn normalized(&self) -> Self {
        Self { requested_shape_ids: self.requested_shape_ids.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect(),
            covered_ranges_by_shape: self.covered_ranges_by_shape.iter().map(|(k,v)| (k.clone(),Self::union(v.clone()))).collect(),
            omitted_ranges: Self::union(self.omitted_ranges.clone()), complete: self.complete, reason: self.reason.clone() }
    }

    fn union(mut ranges: Vec<SourceByteRange>) -> Vec<SourceByteRange> {
        ranges.sort_by_key(|r| (r.start,r.end));
        if ranges.iter().any(|r| r.start < 0 || r.end < r.start) { return ranges; }
        let mut merged: Vec<SourceByteRange> = Vec::new();
        for range in ranges {
            if let Some(last) = merged.last_mut() {
                if range.start <= last.end { last.end = last.end.max(range.end); continue; }
            }
            merged.push(range);
        }
        merged
    }
}
