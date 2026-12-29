use super::FactRouteGroupDetail;
use crate::FactRoutedFinding;

/// A record's route with the decision behind it
/// (`FactTemplateSelector::route_explained`). `entries` is the route the
/// extractor generates from; `groups` is empty for a selector with no router
/// (a span-list selector). Swift: `FactRouteExplanation`.
#[derive(Debug, Clone, PartialEq)]
pub struct FactRouteExplanation {
    pub entries: Vec<FactRoutedFinding>,
    pub groups: Vec<FactRouteGroupDetail>,
}
