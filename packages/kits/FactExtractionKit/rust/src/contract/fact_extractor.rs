use super::{FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractorModelSpec};

pub trait FactExtractor: Send + Sync {
    /// Stable effective execution identity; omit only when the spec fully identifies behavior.
    fn execution_identity(&self) -> Option<String> { None }
    fn spec(&self) -> &FactExtractorModelSpec;
    fn as_shaped(&self) -> Option<&dyn crate::shape_catalog::ShapedFactExtractor> { None }
    /// The template library this extractor fills (ADR-037), or `None` when it
    /// uses none. GeniusLocusKit checks its bits against the estate's recorded
    /// bits at activation and records them.
    fn template_library(&self) -> Option<&crate::FactTemplateLibrary> { None }
    /// The confidence floor to cut this extractor's candidates at while the
    /// estate's `fact_confidence_floor` is unset (GeniusLocusKit): a judge package's
    /// `default_cut` when its judge stage runs,
    /// `None` otherwise, which leaves the floor at its default.
    fn default_confidence_floor(&self) -> Option<f64> { None }
    fn extract(
        &self,
        request: &FactExtractionRequest,
    ) -> Result<FactExtractionResponse, FactExtractionError>;
}
