use super::{inference_failure, GliclassWindow};
use model_runtime_kit::RuntimeFailure;

pub fn label_window(
    ids: Vec<u32>,
    label_count: usize,
    class_token_id: u32,
    text_token_id: u32,
    text_features: bool,
) -> Result<GliclassWindow, RuntimeFailure> {
    let separator = ids
        .iter()
        .position(|id| *id == text_token_id)
        .ok_or_else(|| inference_failure(format!("window missing source marker {text_token_id} in {} tokens", ids.len())))?;
    let starts: Vec<usize> = ids
        .iter()
        .enumerate()
        .filter_map(|(i, id)| (*id == class_token_id).then_some(i))
        .collect();
    if starts.len() != label_count {
        return Err(inference_failure(format!("class marker {class_token_id} count {} differs from labels {label_count}", starts.len())));
    }
    let last_end = if text_features { separator } else { ids.len() };
    let mut label_spans = Vec::with_capacity(label_count);
    for (label_index, start) in starts.iter().copied().enumerate() {
        let end = starts.get(label_index + 1).copied().unwrap_or(last_end);
        if end <= start {
            return Err(inference_failure(format!("empty class span {start}..{end}")));
        }
        label_spans.push((start, end));
    }
    Ok(GliclassWindow { ids, label_spans, separator })
}
