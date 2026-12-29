//! `FactFinderVariant`: one finder variant and its seed members.
use super::FactFinderSeed;
use fact_extraction_kit::FactFinderMember;

/// One finder variant: its router id, model kind and seed members; its
/// probability is the mean of its seeds'. Swift: `FactFinderPackage.Variant`.
#[derive(Clone, Debug)]
pub struct FactFinderVariant {
    pub id: String,
    pub kind: FactFinderMember,
    pub seeds: Vec<FactFinderSeed>,
}
