//! `model_major_order`: the model-grouped order a batch is appended in.

/// Indices `0..items.len()` ordered so that items of one model are adjacent:
/// stable-sorted by `model_id` in UTF-8 byte order. Items of the same model
/// keep their relative order. Appending a batch in this order opens at most
/// one run per model however the batch interleaves its models.
pub fn model_major_order<T>(items: &[T], model_id: impl Fn(&T) -> &str) -> Vec<usize> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| model_id(&items[a]).cmp(model_id(&items[b])));
    order
}
