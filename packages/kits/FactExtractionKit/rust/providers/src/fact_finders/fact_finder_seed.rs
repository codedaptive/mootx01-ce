//! `FactFinderSeed`: one seed member of a finder variant.
use crate::arctic_selector::ArcticMemberManifest;
use crate::gliclass_member::GliclassMemberManifest;
use std::path::PathBuf;

/// One seed member: its directory name (the member's id in the package) and
/// its manifest. Swift: `FactFinderPackage.Seed`.
#[derive(Clone, Debug)]
pub struct FactFinderSeed {
    pub name: String,
    pub directory: PathBuf,
    pub gliclass: Option<GliclassMemberManifest>,
    pub arctic: Option<ArcticMemberManifest>,
}
