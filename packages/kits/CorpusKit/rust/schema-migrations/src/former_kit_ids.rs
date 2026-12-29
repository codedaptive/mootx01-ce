use synapsekit::{VectorRepresentationClaims, VectorStore};

pub(crate) fn former_kit_ids(kit_id: &str) -> &'static [&'static str] {
    match kit_id {
        VectorStore::KIT_ID => VectorStore::FORMER_KIT_IDS,
        VectorRepresentationClaims::KIT_ID => VectorRepresentationClaims::FORMER_KIT_IDS,
        _ => &[],
    }
}
