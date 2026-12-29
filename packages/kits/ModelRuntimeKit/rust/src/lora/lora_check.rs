use super::check_names::check_names;
use super::LORA_FLOAT16;
use super::{LoraAdapterManifest, LoraBaseManifest, LoraInputSpec, LoraRefusal, LoraRole, LoraTensorSpec};

pub fn lora_check(manifest: &LoraAdapterManifest, base: &LoraBaseManifest) -> Result<(), LoraRefusal> {
    let adapter = &manifest.adapter_id;
    if manifest.base_checkpoint_sha256 != base.checkpoint_sha256 {
        return Err(LoraRefusal::BaseChecksumMismatch {
            adapter: adapter.clone(), expected: base.checkpoint_sha256.clone(),
            found: manifest.base_checkpoint_sha256.clone(),
        });
    }
    let projections = base.projections();
    if manifest.projections != projections {
        return Err(LoraRefusal::ProjectionListMismatch {
            adapter: adapter.clone(), expected: projections, found: manifest.projections.clone(),
        });
    }
    let expected = base.adapter_inputs.iter().map(|input| input.name.as_str());
    let found = manifest.tensors.iter().map(|tensor| tensor.name.as_str());
    check_names(adapter, &expected.clone().collect(), &found.clone().collect())?;
    if expected.ne(found) {
        return Err(LoraRefusal::MalformedManifest {
            adapter: adapter.clone(), reason: "tensors are not in feed order".into(),
        });
    }
    let pairs = base.adapter_inputs.iter().zip(&manifest.tensors);
    for (input, spec) in pairs.clone() { check_layout(adapter, input, spec)?; }
    for (input, spec) in pairs {
        let dimension = match input.role {
            LoraRole::A => spec.shape.first(),
            LoraRole::B => spec.shape.last(),
        };
        if dimension != Some(&(manifest.rank as usize)) {
            return Err(LoraRefusal::RankMismatch {
                adapter: adapter.clone(), tensor: input.name.clone(), rank: manifest.rank,
            });
        }
    }
    Ok(())
}

fn check_layout(adapter: &str, input: &LoraInputSpec, spec: &LoraTensorSpec) -> Result<(), LoraRefusal> {
    if let Some(dtype) = [&input.dtype, &spec.dtype].into_iter().find(|dtype| *dtype != LORA_FLOAT16) {
        return Err(LoraRefusal::UnsupportedDType {
            adapter: adapter.into(), tensor: input.name.clone(), dtype: dtype.clone(),
        });
    }
    if spec.shape != input.shape {
        return Err(LoraRefusal::ShapeMismatch {
            adapter: adapter.into(), tensor: input.name.clone(),
            expected: input.shape.clone(), found: spec.shape.clone(),
        });
    }
    Ok(())
}
