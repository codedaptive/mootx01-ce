//! Resolves the hydrated text of a drawer under a representation selector.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use locus_kit::drawer::Drawer;

use super::distilled_rendering::distilled_rendering;
use super::hydration_representation::HydrationRepresentation;

/// Resolve the hydrated text for `drawer` under `selector`. Pure: every
/// variant is derived from `drawer.content` at read time; nothing is stored.
/// `limits` are the caller's reference-expansion limits for the distilled
/// arms; this function supplies no default of its own.
pub fn resolve_hydration_representation(
    selector: HydrationRepresentation,
    drawer: &Drawer,
    limits: ReferenceExpansionLimits,
) -> String {
    use substrate_ml::token_compaction::compact;
    match selector {
        HydrationRepresentation::Content => drawer.content.clone(),
        HydrationRepresentation::ContentTokenized => compact(&drawer.content),
        HydrationRepresentation::Distilled => distilled_rendering(&drawer.content, limits),
        HydrationRepresentation::DistilledTokenized => {
            compact(&distilled_rendering(&drawer.content, limits))
        }
    }
}
