use super::{FactRoutedFinding, FactSelectorPass, FactTemplateSourceSpan};
use crate::FactExtractionError;

/// Splits a source into spans and routes the record (the source's spans) to
/// templates (contract C16 v3). The routing policy (the finder router's trust
/// and cuts, or the standalone Arctic manifest's threshold) belongs to the
/// selector, because it is fitted with the selector's weights. A selector runs
/// its models in passes, one model per pass, so a batch can run every record
/// through one model before the next loads. Swift: `FactTemplateSelector`.
pub trait FactTemplateSelector: Send + Sync {
    /// The content-token budget the extractor passes to the selector's split.
    fn span_budget(&self) -> usize {
        510
    }
    fn split(
        &self,
        text: &str,
        maximum_content_tokens: usize,
    ) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError>;
    /// How many model passes routing a record takes.
    fn find_passes(&self) -> usize;
    /// Pass `pass` (0..`find_passes`) over a record's spans, in record order.
    fn find_pass(&self, pass: usize, spans: &[String]) -> Result<FactSelectorPass, FactExtractionError>;
    /// The record's routed entries from every pass (`passes[i]` is pass i):
    /// each names the span Tiny reads and the template it renders, at most
    /// one per span, template and variant, in send order. An empty list
    /// routes the record nowhere.
    fn route(&self, spans: &[String], passes: &[FactSelectorPass]) -> Result<Vec<FactRoutedFinding>, FactExtractionError>;
    /// `route` with the decision behind it: the same entries, and for a
    /// router each finder group's variant probabilities and output. The
    /// selected-Tiny extractor generates from these entries, so what an
    /// observer sees is the route that ran. A selector without a router:
    /// its entries, no groups.
    fn route_explained(
        &self,
        spans: &[String],
        passes: &[FactSelectorPass],
    ) -> Result<crate::FactRouteExplanation, FactExtractionError> {
        Ok(crate::FactRouteExplanation { entries: self.route(spans, passes)?, groups: Vec::new() })
    }
    /// Every pass over `spans`, then the route.
    fn find(&self, spans: &[String]) -> Result<Vec<FactRoutedFinding>, FactExtractionError> {
        let passes = (0..self.find_passes()).map(|pass| self.find_pass(pass, spans)).collect::<Result<Vec<_>, _>>()?;
        self.route(spans, &passes)
    }
}
