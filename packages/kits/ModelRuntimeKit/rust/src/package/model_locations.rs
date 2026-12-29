use std::path::PathBuf;

use super::{ModelPackageDescriptor, RuntimeFailure};

impl ModelPackageDescriptor {
    /// The model directory and the tokenizer file this descriptor lists, as
    /// `(model, tokenizer)`, both taken from asset paths.
    ///
    /// The tokenizer is the path of the first asset named `tokenizer.json`. The
    /// model directory comes from the first asset whose name starts with
    /// `model/`: its path with the rest of its name (after `model/`) dropped from
    /// the end, so the string form keeps its trailing `/`.
    ///
    /// Returns `AssetMismatch` when either asset is not listed, or when the
    /// model asset's path does not end with its name after `model/`.
    ///
    /// Swift twin: `ModelPackageDescriptor.modelLocations()`
    /// (Sources/ModelRuntimeKit/ModelPackageDescriptor+ModelLocations.swift).
    pub fn model_locations(&self) -> Result<(PathBuf, PathBuf), RuntimeFailure> {
        let tokenizer = self.assets.iter().find(|asset| asset.name == "tokenizer.json");
        let member = self.assets.iter().find_map(|asset| asset.name.strip_prefix("model/").map(|suffix| (asset, suffix)));
        let (Some(tokenizer), Some((member, suffix))) = (tokenizer, member) else {
            return Err(RuntimeFailure::AssetMismatch);
        };
        let model = member.path.strip_suffix(suffix).ok_or(RuntimeFailure::AssetMismatch)?;
        Ok((PathBuf::from(model), PathBuf::from(&tokenizer.path)))
    }
}
