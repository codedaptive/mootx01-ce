// reduction_signals/reduction_candidate_impl.rs
//
// Inherent impl of `ReductionCandidate`.

use genius_locus_kit::recall::RecallHit;
use locus_kit::adjectives::State;

use super::ReductionCandidate;

impl ReductionCandidate {
    /// Build a reduction candidate from a GLK recall hit at coarse-pool
    /// position `coarse_rank`. An unhydrated hit (no drawer) yields empty
    /// content and an unanchored lattice. The temporal fields come from the
    /// drawer's body-free columns.
    pub fn from_hit(
        hit: &RecallHit,
        coarse_rank: usize,
        node_names: &std::collections::HashMap<String, (String, String)>,
    ) -> Self {
        // Bits 0–5 of the adjective bitmap hold the state axis (cookbook §2.3).
        // Decode to a State and ask the Cluster-A predicate; no body is read.
        let (content, room, udc_code, qid, udc_facets, event_time, filed_at, is_currently_believed) =
            match &hit.drawer {
                Some(d) => {
                    let state = State::from_raw(d.adjective_bitmap & 0x3F);
                    // Room display name comes from the node tree, resolved through the
                    // node_names map keyed by parent_node_id.
                    let (_wing, room) = node_names
                        .get(&d.parent_node_id)
                        .cloned()
                        .unwrap_or_default();
                    (
                        d.content.clone(),
                        room,
                        d.udc_code.clone(),
                        d.wikidata_qid.clone().unwrap_or_default(),
                        d.udc_facets.clone(),
                        Some(d.event_time),
                        Some(d.filed_at),
                        state.is_cluster_a(),
                    )
                }
                None => (
                    String::new(), String::new(), String::new(), String::new(),
                    None, None, None, true,
                ),
            };
        ReductionCandidate {
            id: hit.id.clone(),
            content,
            room,
            score: hit.score,
            udc_code,
            qid,
            udc_facets,
            coarse_rank,
            event_time,
            filed_at,
            is_currently_believed,
            // precision_score is populated by the composition fold; zero here
            // because from_hit builds pre-fold candidates.
            precision_score: 0.0,
        }
    }
}
