use crate::lattice_class_token_pooling::LatticeClassTokenPooling;
use crate::lattice_classifier_window::LatticeClassifierWindow;

/// Builds row-major class pooling weights: one row per label span and
/// `length` columns. Each span must satisfy `start < end <= length`, keeping
/// its indices in its row. Production callers guarantee this with
/// `label_window` and the matching length. Invalid spans return no error:
/// indexing/slicing can panic or write into another row.
/// First-token pooling selects the marker; average pooling weights the whole span.
pub fn label_pool(
    window: &LatticeClassifierWindow,
    pooling: LatticeClassTokenPooling,
    length: usize,
) -> Vec<f32> {
    let mut pool = vec![0.0; window.label_spans.len() * length];
    for (label, &(start, end)) in window.label_spans.iter().enumerate() {
        match pooling {
            LatticeClassTokenPooling::First => pool[label * length + start] = 1.0,
            LatticeClassTokenPooling::Average => {
                let weight = 1.0 / (end - start) as f32;
                pool[label * length + start..label * length + end].fill(weight);
            }
        }
    }
    pool
}
