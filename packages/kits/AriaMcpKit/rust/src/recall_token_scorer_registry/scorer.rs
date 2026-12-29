//! `scorer`: the token scorer registered for an estate, if any.
use std::sync::Arc;
use context_distill_lib::learned_evidence_compression::TokenScorer;
use genius_locus_kit::EstateHandle;

use super::locked;

pub fn scorer(handle:&EstateHandle)->Option<Arc<dyn TokenScorer>> {
    locked().get(handle).cloned()
}
