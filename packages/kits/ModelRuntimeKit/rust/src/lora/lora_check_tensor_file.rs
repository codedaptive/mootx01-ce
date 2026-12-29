use super::check_names::check_names;
use super::{LoraAdapterManifest, LoraRefusal, LoraTensorFile, LORA_FLOAT16};

pub fn lora_check_tensor_file(manifest: &LoraAdapterManifest, file: &LoraTensorFile) -> Result<(), LoraRefusal> {
    let adapter = &manifest.adapter_id;
    check_names(adapter, &manifest.tensors.iter().map(|spec| spec.name.as_str()).collect(),
        &file.tensors.keys().map(String::as_str).collect())?;
    for spec in &manifest.tensors {
        if spec.dtype != LORA_FLOAT16 {
            return Err(LoraRefusal::UnsupportedDType {
                adapter: adapter.clone(), tensor: spec.name.clone(), dtype: spec.dtype.clone(),
            });
        }
        let tensor = &file.tensors[&spec.name];
        if tensor.shape != spec.shape {
            return Err(LoraRefusal::ShapeMismatch {
                adapter: adapter.clone(), tensor: spec.name.clone(),
                expected: spec.shape.clone(), found: tensor.shape.clone(),
            });
        }
    }
    Ok(())
}
