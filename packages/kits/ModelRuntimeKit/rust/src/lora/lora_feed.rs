use std::collections::BTreeSet;
use super::check_names::check_names;
use super::{LoraAdapter, LoraBaseManifest, LoraRefusal, LoraTensor};

pub fn lora_feed<'a>(adapter: &'a LoraAdapter, base: &LoraBaseManifest, step_inputs: &[&str])
    -> Result<Vec<&'a LoraTensor>, LoraRefusal> {
    let expected = base.adapter_inputs.iter().map(|input| input.name.as_str());
    let names: BTreeSet<_> = expected.clone().collect();
    for &input in step_inputs {
        if names.contains(input) { return Err(LoraRefusal::AdapterInputInStep { input: input.into() }); }
    }
    let found = adapter.tensors.iter().map(|tensor| tensor.name.as_str());
    if expected.ne(found.clone()) {
        check_names(&adapter.adapter_id, &names, &found.collect())?;
        return Err(LoraRefusal::MalformedManifest {
            adapter: adapter.adapter_id.clone(), reason: "tensors are not in feed order".into(),
        });
    }
    for (tensor, input) in adapter.tensors.iter().zip(&base.adapter_inputs) {
        if tensor.shape != input.shape {
            return Err(LoraRefusal::ShapeMismatch {
                adapter: adapter.adapter_id.clone(), tensor: tensor.name.clone(),
                expected: input.shape.clone(), found: tensor.shape.clone(),
            });
        }
    }
    Ok(adapter.tensors.iter().collect())
}
