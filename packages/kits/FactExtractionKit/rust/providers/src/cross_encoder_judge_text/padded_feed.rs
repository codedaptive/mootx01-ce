/// `ce_feed`: the ids right-padded to `max_tokens` with `pad_id`, and the
/// attention mask (1 for each real token, 0 for padding), both int64 as the
/// ONNX graph takes them.
pub fn padded_feed(ids: &[u32], max_tokens: usize, pad_id: u32) -> (Vec<i64>, Vec<i64>) {
    let pad = max_tokens.saturating_sub(ids.len());
    let mut input_ids: Vec<i64> = ids.iter().copied().map(i64::from).collect();
    input_ids.resize(ids.len() + pad, i64::from(pad_id));
    let mut mask = vec![1; ids.len()];
    mask.resize(ids.len() + pad, 0);
    (input_ids, mask)
}
