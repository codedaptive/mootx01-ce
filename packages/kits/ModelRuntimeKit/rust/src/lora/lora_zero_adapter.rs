use super::{lora_element_count, LoraAdapter, LoraBaseManifest, LoraTensor};

pub fn lora_zero_adapter(base: &LoraBaseManifest) -> LoraAdapter {
    let tensors = base.adapter_inputs.iter().map(|input| LoraTensor {
        name: input.name.clone(), shape: input.shape.clone(), bits: vec![0; lora_element_count(&input.shape).unwrap_or_default()],
    }).collect();
    LoraAdapter { adapter_id: "zero".into(), rank: 0, alpha: 0.0, templates: Vec::new(), tensors, installed_bytes: 0 }
}
