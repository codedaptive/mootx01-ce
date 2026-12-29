//! `FactFinderMemberRef`: one seed member in pass order.
use super::{FactFinder, FactFinderSeed, FactFinderVariant};

/// One seed member in pass order: its finder, variant and seed. Swift:
/// `FactFinderPackage.Member`.
#[derive(Clone, Debug)]
pub struct FactFinderMemberRef<'a> {
    pub finder: &'a FactFinder,
    pub variant: &'a FactFinderVariant,
    pub seed: &'a FactFinderSeed,
}
