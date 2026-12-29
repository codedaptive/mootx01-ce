use super::{onnx_gliclass_member_files, GliclassMemberManifest, MEMBER_MANIFEST};
use crate::onnx_gliclass_member::member_inputs;
use crate::onnx_graph::onnx_member_keys;
use std::path::Path;

pub fn load_gliclass_finder_member(directory: &Path) -> Result<GliclassMemberManifest, String> {
    let manifest = GliclassMemberManifest::load(directory, "gliclass-onnx")?;
    let keys = std::fs::read(directory.join(MEMBER_MANIFEST)).unwrap_or_default();
    if !onnx_member_keys(&keys, member_inputs(manifest.text_features)) {
        return Err("invalid GLiClass finder member".into());
    }
    onnx_gliclass_member_files(directory)?;
    Ok(manifest)
}

#[cfg(test)]
#[path = "load_gliclass_finder_member_tests.rs"]
mod tests;
