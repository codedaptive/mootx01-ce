use super::{LoraBaseManifest, LoraGraphInput, LoraRefusal, LORA_FLOAT16};

pub fn lora_check_graph_inputs(base: &LoraBaseManifest, inputs: &[LoraGraphInput], graph: &str)
    -> Result<(), LoraRefusal> {
    let malformed = |reason| LoraRefusal::MalformedBaseManifest { reason };
    for spec in &base.adapter_inputs {
        let name = &spec.name;
        let input = inputs.iter().find(|input| input.name == *name)
            .ok_or_else(|| malformed(format!("the {graph} graph is missing adapter input {name}")))?;
        let found = input.shape.iter().map(|&dim| usize::try_from(dim).ok());
        if found.ne(spec.shape.iter().copied().map(Some)) {
            return Err(malformed(format!(
                "the {graph} graph has adapter input {name} of shape {:?}; expected {:?}", input.shape, spec.shape
            )));
        }
        if spec.dtype != LORA_FLOAT16 || !input.is_float16 {
            return Err(malformed(format!("the {graph} graph has adapter input {name}, which must be float16")));
        }
    }
    Ok(())
}
