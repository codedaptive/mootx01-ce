//! `TypedFactProgress`: the typed fact progress checkpoint and its coverage.

use std::collections::BTreeMap;

use crate::derivations::{DerivationCoverage, SourceByteRange};
use super::TypedFactCandidate;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all="camelCase")]
pub(crate) struct TypedFactProgress {
    /// None is the legacy full catalog; explicit subsets preserve narrow recipe coverage.
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub covered_shape_ids: Option<Vec<String>>,
    pub candidates: Vec<TypedFactCandidate>,
    pub covered_ranges: Vec<SourceByteRange>,
    /// Completed shape groups from an incomplete provider call. These never
    /// count as full source coverage until all requested shapes are retried.
    #[serde(default)]
    pub partial_ranges_by_shape: BTreeMap<String, Vec<SourceByteRange>>,
    #[serde(default)]
    pub template_selections: BTreeMap<String, DerivationCoverage>,
    pub qualified_excluded_shapes: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub qualified_exclusion_ranges: BTreeMap<String, Vec<SourceByteRange>>,
    #[serde(default)]
    pub rejection_reason_counts: Option<BTreeMap<String, i64>>,
}
impl TypedFactProgress {
    pub fn coverage(&self) -> DerivationCoverage {
        let shapes: Vec<String> = self.covered_shape_ids.clone().unwrap_or_else(||
            fact_extraction_kit::FactShapeCatalog::SHAPES.iter().map(|s|s.id.into()).collect());
        // A key with recorded ranges cites a chunk qualification (a scoped
        // clause). A key with none is written as a whole-source clause, since an
        // empty scope would not parse.
        let reason = if self.qualified_excluded_shapes.is_empty() { None } else {
            Some(crate::derivations::exclusion_reason::format_exclusions(&self.qualified_excluded_shapes.iter().map(|(key,ids)| {
                let mut shapes=ids.clone();shapes.sort();
                crate::derivations::exclusion_reason::ExclusionClause { digest: key.clone(), shapes,
                    scope: self.qualified_exclusion_ranges.get(key).filter(|ranges| !ranges.is_empty()).cloned() }
            }).collect::<Vec<_>>()))
        };
        let reason=if self.template_selections.is_empty() {reason} else {
            Some(crate::derivations::exclusion_reason::format_routing(reason,&self.template_selections))
        };
        DerivationCoverage::new(shapes.clone(),shapes.iter().map(|id| {
            let mut ranges=self.covered_ranges.clone();
            if let Some(partial)=self.partial_ranges_by_shape.get(id) {ranges.extend(partial.clone());}
            (id.clone(),ranges)
        }).collect(),vec![],true,reason)
    }
}
