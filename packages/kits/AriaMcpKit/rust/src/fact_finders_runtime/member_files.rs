pub(super) struct MemberFiles {
    pub(super) architecture: &'static str,
    pub(super) backend_abi: &'static str,
    pub(super) names: Vec<String>,
    pub(super) checkpoint: &'static str,
    pub(super) tokenizer: Option<&'static str>,
    pub(super) precision: &'static str,
}
