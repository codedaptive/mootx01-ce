use super::*;
use crate::open_current_schemas::{FormerKitId, former_ids};

pub(super) fn engine_former_ids() -> Vec<FormerKitId> {
    let mut former = former_ids(VectorStore::FORMER_KIT_IDS, VectorStore::KIT_ID);
    former.extend(former_ids(VectorRepresentationClaims::FORMER_KIT_IDS, VectorRepresentationClaims::KIT_ID));
    former
}
