//! `GliclassRuntimeShape`: the static limits a GLiClass finder member runs under.
use super::ClassTokenPooling;
use crate::gliclass_member::GliclassMemberManifest;
use model_runtime_kit::{ModelPackageDescriptor, RuntimeFailure};
use std::path::Path;

/// The static limits a GLiClass finder member runs under, as its
/// `member_manifest.json` states them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GliclassRuntimeShape {
    /// Most labels per request; the config's `max_num_classes` must equal it.
    pub label_capacity: usize,
    /// Token positions per window, specials and label block included.
    pub sequence_length: usize,
    /// Logits are divided by this before the sigmoid (1 leaves them as trained).
    pub temperature: f64,
    /// Class feature pooling stated by the member manifest.
    pub class_token_pooling: ClassTokenPooling,
}

impl GliclassRuntimeShape {
    pub fn for_package(descriptor: &ModelPackageDescriptor, runtime: &str) -> Result<Self, RuntimeFailure> {
        Self::member_manifest(descriptor, runtime).map(|manifest| manifest.shape())
    }

    pub fn member_manifest(descriptor: &ModelPackageDescriptor, runtime: &str) -> Result<GliclassMemberManifest, RuntimeFailure> {
        let Some(asset) = descriptor.assets.iter().find(|a| a.name == crate::gliclass_member::MEMBER_MANIFEST) else {
            return Err(RuntimeFailure::UnsupportedPackage);
        };
        let directory = Path::new(&asset.path).parent().ok_or(RuntimeFailure::AssetMismatch)?;
        GliclassMemberManifest::load(directory, runtime).map_err(|_| RuntimeFailure::UnsupportedPackage)
    }
}
