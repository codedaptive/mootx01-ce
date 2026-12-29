//! The recall-side request preparation and row projection of
//! `SelectedOrchestrationLower`: filters, grounding cues, compact rows and node
//! names.
use std::collections::HashMap;

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::filter::Filter;
use locus_kit::provenance::Sensitivity;
use uuid::Uuid;

use crate::v2::orchestration::{V2CompactMemory, V2OrchestrationFailure};
use crate::v2::render;

use super::SelectedOrchestrationLower;

impl<'a> SelectedOrchestrationLower<'a> {
    pub(super) fn filter(value: Option<&str>) -> Result<Vec<Filter>, V2OrchestrationFailure> {
        use locus_kit::drawer_operational::DrawerFeatureFlags;

        match value {
            None => Ok(Vec::new()),
            Some("unconfirmed") => Ok(vec![Filter::Unconfirmed]),
            Some("userConfirmed") => Ok(vec![Filter::UserConfirmed]),
            Some("exportable") => Ok(vec![Filter::Exportable]),
            Some("contained") => Ok(vec![Filter::Contained]),
            Some("currentlyBelieve") => Ok(vec![Filter::CurrentlyBelieve]),
            Some("pinned") => Ok(vec![Filter::HasFeatureFlag(DrawerFeatureFlags::IS_PINNED)]),
            Some("hasLinks") => Ok(vec![Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_LINKS)]),
            Some(_) => Err(V2OrchestrationFailure::LowerUnavailable),
        }
    }

    pub(super) fn grounding_terms(query: &str) -> Vec<String> {
        // This is the typed equivalent of GroundedSynthesis's caller-side cue
        // selection. It is local request preparation, never a dispatch call.
        const STOPWORDS: &[&str] = &[
            "the", "and", "for", "are", "was", "were", "has", "have", "had", "did", "does", "not",
            "with", "that", "this", "from", "they", "their", "them", "then", "than", "there", "these",
            "those", "you", "your", "what", "when", "where", "which", "who", "whom", "why", "how",
            "will", "would", "could", "should", "about", "been", "being", "into", "over", "under", "after",
            "before", "between", "during", "any", "all", "each", "most", "some", "such", "can", "may",
            "might", "must", "shall", "its", "his", "her", "him", "she", "our", "out", "but", "per",
            "via", "also", "just", "only", "very", "much", "more",
        ];
        let mut terms = Vec::new();
        for raw in query.split(|character: char| !character.is_alphanumeric()) {
            let term = raw.to_lowercase();
            if term.is_empty()
                || (term.chars().count() < 3 && !term.chars().any(|character| character.is_numeric()))
                || STOPWORDS.contains(&term.as_str())
                || terms.contains(&term)
            {
                continue;
            }
            terms.push(term);
            if terms.len() == 12 {
                break;
            }
        }
        terms
    }

    pub(super) fn compact_memory(drawer: &locus_kit::drawer::Drawer) -> Result<V2CompactMemory, V2OrchestrationFailure> {
        if !matches!(
            Sensitivity::from_provenance_fail_closed(drawer.provenance),
            Sensitivity::Normal | Sensitivity::Elevated
        ) {
            return Err(V2OrchestrationFailure::LowerUnavailable);
        }
        Ok(V2CompactMemory {
            memory_id: Uuid::parse_str(&drawer.id).map_err(|_| V2OrchestrationFailure::LowerUnavailable)?,
            // 512-scalar compact form is the frozen v2 contract; subject and context
            // must carry identical text across both ports.
            subject: drawer.subject.as_deref().map(render::compact_text),
            score: None,
            provenance: Some(format!("{:?}", drawer.source_type()).to_lowercase()),
            // context carries the drawer's subject so every compact row exposes the
            // one-sentence assertion the user filed, matching the search-path
            // compact shape.
            // 512-scalar compact form is the frozen v2 contract; subject and context
            // must carry identical text across both ports.
            context: drawer.subject.as_deref().map(render::compact_text),
            // One shared helper, no second copy of the 512-scalar rule.
            excerpt: (!drawer.content.is_empty()).then(|| render::compact_text(&drawer.content)),
            event_time: Some(crate::result_composer::iso8601_flex(drawer.event_time)),
        })
    }

    pub(super) fn node_names(
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
    ) -> Result<HashMap<String, (String, String)>, V2OrchestrationFailure> {
        let drawers = coordinator
            .all_drawers(handle)
            .map_err(|_| V2OrchestrationFailure::LowerUnavailable)?;
        let node_ids: Vec<_> = drawers.into_iter().map(|drawer| drawer.parent_node_id).collect();
        coordinator
            .try_resolve_drawer_node_names(handle, &node_ids)
            .map_err(|_| V2OrchestrationFailure::LowerUnavailable)
    }
}
