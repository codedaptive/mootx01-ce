// fdc_semantic_ranker/expected_model_size.rs — expected_model_size, the model byte length the metadata implies.

pub(super) fn expected_model_size(feature_count: usize, entry_count: usize) -> Option<usize> {
    20usize
        .checked_add(feature_count.checked_add(1)?.checked_mul(4)?)?
        .checked_add(entry_count.checked_mul(3)?)
}
