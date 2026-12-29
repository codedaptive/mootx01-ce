use model_runtime_kit::RuntimeFailure;

use crate::inference_failure::inference_failure;
use crate::lattice_classifier_window::LatticeClassifierWindow;

/// The window's label spans and source-marker position.
/// The last label's span ends at the window's end.
pub fn label_window(
    ids: Vec<u32>,
    label_count: usize,
    class_token_id: u32,
    text_token_id: u32,
) -> Result<LatticeClassifierWindow, RuntimeFailure> {
    let separator = ids
        .iter()
        .position(|id| *id == text_token_id)
        .ok_or_else(|| {
            inference_failure(format!(
                "window missing source marker {text_token_id} in {} tokens",
                ids.len()
            ))
        })?;
    let starts: Vec<usize> = ids
        .iter()
        .enumerate()
        .filter_map(|(i, id)| (*id == class_token_id).then_some(i))
        .collect();
    if starts.len() != label_count {
        return Err(inference_failure(format!(
            "class marker {class_token_id} count {} differs from labels {label_count}",
            starts.len()
        )));
    }
    let mut label_spans = Vec::with_capacity(label_count);
    for (label_index, start) in starts.iter().copied().enumerate() {
        let end = starts
            .get(label_index + 1)
            .copied()
            .unwrap_or(ids.len());
        if end <= start {
            return Err(inference_failure(format!("empty class span {start}..{end}")));
        }
        label_spans.push((start, end));
    }
    Ok(LatticeClassifierWindow {
        ids,
        label_spans,
        separator,
    })
}
