use std::collections::BTreeSet;
use crate::RuntimeFailure;
use super::{
    LoraBaseManifest, LoraGraphInput, ResidentStepLayout, LORA_FLOAT16,
};

pub fn read_resident_step_layout(
    base: &LoraBaseManifest,
    graphs: &[Vec<LoraGraphInput>],
    requiring_present: bool,
    extend_token_shape: Option<&[i64]>,
) -> Result<ResidentStepLayout, RuntimeFailure> {
    let reference = graphs.first().and_then(|graph| {
        graph.iter().find(|tensor| tensor.name == ResidentStepLayout::STATE_NAMES[0])
    }).ok_or(RuntimeFailure::AssetMismatch)?;
    let shape = reference.shape.iter().copied().map(positive_dimension).collect::<Result<Vec<_>, _>>()?;
    let layers = base.adapter_inputs.iter().map(|input| input.layer).collect::<BTreeSet<_>>();
    if shape.len() != 5 || shape[0] != layers.len() {
        return Err(RuntimeFailure::AssetMismatch);
    }
    let names: Vec<_> = ResidentStepLayout::STATE_NAMES.into_iter().map(str::to_owned).collect();
    for graph in graphs {
        for name in &names {
            check_state(graph, name, &reference.shape)?;
            if requiring_present {
                check_state(graph, &format!("{}{name}", ResidentStepLayout::PRESENT_PREFIX), &reference.shape)?;
            }
        }
    }
    let extend_chunk_length = extend_token_shape.map(|dims| {
        positive_dimension(*dims.last().ok_or(RuntimeFailure::AssetMismatch)?)
    }).transpose()?;
    ResidentStepLayout::new(names, shape, LORA_FLOAT16.into(), extend_chunk_length)
}

fn check_state(graph: &[LoraGraphInput], name: &str, shape: &[i64]) -> Result<(), RuntimeFailure> {
    let mut tensors = graph.iter().filter(|tensor| tensor.name == name).peekable();
    if tensors.peek().is_none() || tensors.any(|tensor| !tensor.is_float16 || tensor.shape != shape) {
        return Err(RuntimeFailure::AssetMismatch);
    }
    Ok(())
}

fn positive_dimension(dim: i64) -> Result<usize, RuntimeFailure> {
    usize::try_from(dim).ok().filter(|&n| n > 0).ok_or(RuntimeFailure::AssetMismatch)
}
