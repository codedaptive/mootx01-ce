use half::f16;
use model_runtime_kit::{lora_element_count, ResidentStepLayout, RuntimeFailure};

pub(crate) fn zeroed_states(layout: &ResidentStepLayout) -> Result<Vec<(String, Vec<f16>)>, RuntimeFailure> {
    let count = lora_element_count(layout.shape()).ok_or(RuntimeFailure::AssetMismatch)?;
    let mut states = Vec::with_capacity(layout.names().len());
    for name in layout.names() {
        let mut data = Vec::new();
        data.try_reserve_exact(count).map_err(|_| RuntimeFailure::InferenceFailed)?;
        data.resize(count, f16::ZERO);
        states.push((name.clone(), data));
    }
    Ok(states)
}
