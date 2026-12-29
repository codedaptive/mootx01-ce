//! commands/models/manifest_entry.rs — one package of the models manifest.

use model_runtime_kit::PinnedFile;

/// One package of the models manifest. See `ModelsManifest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry {
    pub id: String,
    pub kind: String,
    pub shape: Option<String>,
    pub runtime: String,
    pub url: String,
    pub sha256: String,
    pub weights_id: String,
    pub files: Vec<PinnedFile>,
    pub is_default: bool,
}
