use super::LoraRefusal;

pub fn lora_prefill_length(input_shape: &[i64]) -> Result<usize, LoraRefusal> {
    input_shape.last().and_then(|length| usize::try_from(*length).ok()).filter(|length| *length > 0)
        .ok_or_else(|| LoraRefusal::MalformedBaseManifest {
            reason: format!("prefill length is not fixed by token input shape {input_shape:?}"),
        })
}
