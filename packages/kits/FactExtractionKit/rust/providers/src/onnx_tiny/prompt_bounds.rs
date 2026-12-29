pub(super) struct PromptBounds {
    pub(super) maximum_input_tokens: Option<usize>,
    pub(super) maximum_tokens: usize,
    pub(super) maximum_new_tokens: usize,
    pub(super) prefill_tokens: usize,
}
