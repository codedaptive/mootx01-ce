//! Public GLK facade for policy-aware canonical fact enumeration.
use crate::{coordinator::{EstateCoordinator, GeniusLocusKitError}, handle::EstateHandle};
use locus_kit::fact_query::{FactCoverageResolver, FactQuery, FactQueryPage};

impl EstateCoordinator {
    pub fn canonical_fact_values(&self, handle: &EstateHandle, fact_ids: &[String])
        -> Result<std::collections::BTreeMap<String,locus_kit::fact_query::KGFactCanonicalValue>,GeniusLocusKitError> {
        self.estate_for(handle)?.canonical_fact_values(fact_ids).map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure {reason:error.to_string()})
    }

    pub fn query_facts(&self, handle: &EstateHandle, query: &FactQuery,
                       coverage: Option<&dyn FactCoverageResolver>)
        -> Result<FactQueryPage, GeniusLocusKitError> {
        use fact_extraction_kit::FactShapeCatalog;
        if query.catalog_id != FactShapeCatalog::CATALOG_ID
            || query.shape_id.as_ref().is_some_and(|id| FactShapeCatalog::shape(id).is_none())
            || query.predicate_ids.is_empty()
            || query.predicate_ids.iter().any(|id| FactShapeCatalog::shape_for_predicate(id).is_none()) {
            return Err(GeniusLocusKitError::UnderlyingEstateFailure {
                reason: "unknown canonical fact catalog, shape or predicate".into() });
        }
        let mut page = self.estate_for(handle)?.query_facts(query, coverage)
            .map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure { reason: error.to_string() })?;
        if coverage.is_none() { page.coverage = self.fact_query_coverage(handle, query)?; }
        Ok(page)
    }
}
