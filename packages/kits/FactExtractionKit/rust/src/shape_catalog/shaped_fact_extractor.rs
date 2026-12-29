use super::{FactBatchCancellation, FactShapeCapability, ShapedFactRequest, ShapedFactResult};
use crate::FactExtractionError;

pub trait ShapedFactExtractor: Send + Sync {
    fn selects_templates(&self) -> bool { false }
    fn shape_capabilities(&self) -> Vec<FactShapeCapability>;
    fn extract_shaped(&self, request: &ShapedFactRequest) -> Result<ShapedFactResult, FactExtractionError>;
    /// Prepares the answers `requests` will need, stage by stage, before they
    /// are extracted one by one; `extract_shaped` then gives each the result it
    /// would have had without the prefetch. GeniusLocusKit's fact batch calls
    /// it with the batch's requests and its cancellation, and ends it with
    /// `end_prefetch`; once `cancellation` is cancelled the prefetch calls no
    /// further model. Default: no prefetch, each request runs its stages when
    /// it is extracted.
    fn prefetch(&self, _requests: &[ShapedFactRequest], _cancellation: &FactBatchCancellation) {}
    /// Drops what `prefetch` prepared.
    fn end_prefetch(&self) {}
}
