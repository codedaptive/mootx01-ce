use crate::api_payloads::{
    AriaCommunityDescriptor, AriaFoldDescriptor, GraphCommunityPayload, GraphFoldPayload,
};

use super::{FdcFacts, MootManager};

impl MootManager {
    /// Enrich governor community descriptors to the browser wire shape
    /// (community enrichment): `{id, size, dominantUdcCode}` → `{id, code, label, size}`.
    ///
    /// The dominant UDC code is resolved to its FDC heading label via
    /// `fdc.label` (`LatticeFdc` in production: the bundled taxonomy, never
    /// estate content) and the code itself is passed through: the dashboard
    /// derives the community color from its digits (hundreds → hue, tens →
    /// shade, ones → brightness).
    /// The code crosses this surface on the same basis as `/api/lattice`,
    /// which already serves raw classification codes — a code is a pure
    /// function of the pinned public frame, never memory content. An empty
    /// or absent code yields explicit nulls. Governor order is preserved.
    pub(super) fn enrich_communities(
        raw: &[AriaCommunityDescriptor],
        fdc: &dyn FdcFacts,
    ) -> Vec<GraphCommunityPayload> {
        raw.iter()
            .map(|d| {
                let code = d
                    .dominant_udc_code
                    .as_deref()
                    .filter(|c| !c.is_empty() && *c != "000")
                    .map(str::to_owned);
                let label = code.as_deref().and_then(|code| fdc.label(code));
                GraphCommunityPayload {
                    id: d.id,
                    code,
                    label,
                    size: d.size,
                    stable_key: d.stable_key.clone(),
                    x: d.x, y: d.y, z: d.z,
                    fold_count: d.fold_count,
                    representative_ids: d.representative_ids.clone(),
                    classification_purity: d.classification_purity,
                }
            })
            .collect()
    }

    pub(super) fn enrich_folds(raw: &[AriaFoldDescriptor], fdc: &dyn FdcFacts) -> Vec<GraphFoldPayload> {
        raw.iter().map(|descriptor| {
            let code = descriptor.dominant_udc_code.as_deref()
                .filter(|code| !code.is_empty() && *code != "000").map(str::to_owned);
            let label = code.as_deref().and_then(|code| fdc.label(code));
            GraphFoldPayload {
                stable_key: descriptor.stable_key.clone(),
                community_key: descriptor.community_key.clone(),
                code, label, size: descriptor.size,
                x: descriptor.x, y: descriptor.y, z: descriptor.z,
                representative_ids: descriptor.representative_ids.clone(),
            }
        }).collect()
    }
}
