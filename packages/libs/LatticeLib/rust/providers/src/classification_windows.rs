use model_runtime_kit::RuntimeFailure;

use crate::inference_failure::inference_failure;
use crate::limits::{MAX_WINDOWS, TEXT_TOKEN_ID};

/// Keep the exact encoded label prefix and model suffix in every window. The
/// text is encoded once, so windows never split UTF-8 or retokenize a normalized
/// fragment differently. Max pooling expresses multi-label evidence anywhere
/// in the complete source, without dilution by unrelated windows. Uses the
/// ModernBERT source marker; `limit` is the caller's window length.
pub fn classification_windows(
    ids: &[u32],
    special: &[u32],
    limit: usize,
) -> Result<Vec<Vec<u32>>, RuntimeFailure> {
    classification_windows_for(ids, special, limit, TEXT_TOKEN_ID)
}

/// Windows of at most `limit` ids: the ids up to and including the source
/// marker and the trailing special ids go into every window; the source ids
/// between them are cut into slices of `capacity = limit - overhead` that
/// overlap by `min(32, capacity / 4)`. `ResourceDenied` when no source id fits
/// beside the label block, checked first, so it includes a prompt with no
/// source text whose label block and specials take the whole limit. Otherwise
/// a prompt that fits is one window, unchanged; `ResourceDenied` when the
/// source needs more than 32 windows. The caller caps `limit` at the
/// package's sequence length.
pub(crate) fn classification_windows_for(
    ids: &[u32],
    special: &[u32],
    limit: usize,
    text_token_id: u32,
) -> Result<Vec<Vec<u32>>, RuntimeFailure> {
    if ids.len() != special.len() {
        return Err(inference_failure("token IDs and special mask lengths differ"));
    }
    let start = ids
        .iter()
        .position(|id| *id == text_token_id)
        .ok_or_else(|| {
            inference_failure(format!(
                "missing source marker {text_token_id} in {} tokens",
                ids.len()
            ))
        })?
        + 1;
    let mut end = ids.len();
    while end > start && special[end - 1] != 0 {
        end -= 1;
    }
    let overhead = start + ids.len() - end;
    let capacity = limit
        .checked_sub(overhead)
        .filter(|n| *n > 0)
        .ok_or(RuntimeFailure::ResourceDenied)?;
    if ids.len() <= limit {
        return Ok(vec![ids.to_vec()]);
    }
    let overlap = 32.min(capacity / 4);
    let stride = capacity - overlap;
    let text_length = end - start;
    if text_length > capacity + stride * (MAX_WINDOWS - 1) {
        return Err(RuntimeFailure::ResourceDenied);
    }
    let mut windows = Vec::new();
    let mut cursor = start;
    while cursor < end {
        let stop = (cursor + capacity).min(end);
        let mut window = Vec::with_capacity(overhead + stop - cursor);
        window.extend_from_slice(&ids[..start]);
        window.extend_from_slice(&ids[cursor..stop]);
        window.extend_from_slice(&ids[end..]);
        windows.push(window);
        if stop == end {
            break;
        }
        cursor = stop - overlap;
    }
    Ok(windows)
}
