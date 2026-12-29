use std::path::Path;
use crate::InstalledModelPackage;
use super::lora_adapter_manifest::FILE_NAME;
use super::installed_file_bytes::installed_file_bytes;
use super::{LoraAdapter, LoraAdapterManifest, LoraBaseManifest, LoraInputSpec, LoraRefusal, LoraRole,
    LoraTensor, LoraTensorFile, lora_check, lora_check_tensor_file, lora_scale};

pub fn load_lora_adapter(dir: &Path, base: &LoraBaseManifest) -> Result<LoraAdapter, LoraRefusal> {
    let package = dir.file_name().unwrap_or(dir.as_os_str()).to_string_lossy();
    let invalid = |error: String| LoraRefusal::MalformedManifest {
        adapter: package.to_string(), reason: format!("install record: {error}"),
    };
    let record = InstalledModelPackage::read(dir).map_err(invalid)?
        .ok_or_else(|| LoraRefusal::AdapterNotInstalled { adapter: package.to_string() })?;
    record.verify(dir).map_err(invalid)?;
    const TENSOR_FILE: &str = "adapter.safetensors";
    for name in [FILE_NAME, TENSOR_FILE] {
        if record.files.iter().all(|file| file.path != name) {
            return Err(LoraRefusal::MalformedManifest {
                adapter: package.to_string(), reason: format!("{name} is not listed in the install record"),
            });
        }
    }
    let manifest_bytes = std::fs::read(dir.join(FILE_NAME))
        .map_err(|error| LoraRefusal::MalformedManifest { adapter: package.to_string(), reason: error.to_string() })?;
    let manifest = LoraAdapterManifest::from_slice(&package, &manifest_bytes)?;
    lora_check(&manifest, base)?;
    let adapter = &manifest.adapter_id;
    let tensor_bytes = std::fs::read(dir.join(TENSOR_FILE))
        .map_err(|error| LoraRefusal::MalformedTensorFile { adapter: adapter.clone(), reason: error.to_string() })?;
    let mut file = LoraTensorFile::from_slice(adapter, &tensor_bytes)?;
    lora_check_tensor_file(&manifest, &file)?;
    let tensors = base.adapter_inputs.iter()
        .filter_map(|input| file.tensors.remove(&input.name).map(|tensor| bind_tensor(&manifest, input, tensor)))
        .collect();
    Ok(LoraAdapter {
        adapter_id: manifest.adapter_id, rank: manifest.rank, alpha: manifest.alpha,
        templates: manifest.templates, tensors, installed_bytes: installed_file_bytes(&record),
    })
}

fn bind_tensor(manifest: &LoraAdapterManifest, input: &LoraInputSpec, mut tensor: LoraTensor) -> LoraTensor {
    if input.role == LoraRole::B { tensor.bits = lora_scale(&tensor.bits, manifest.alpha, manifest.rank); }
    tensor
}
