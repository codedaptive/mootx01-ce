pub(crate) struct FactsBackfillRan {
    pub(crate) facts: Vec<(String, String)>,
    pub(crate) drawers: usize,
    pub(crate) next: Option<String>,
    pub(crate) gave_way: bool,
    pub(crate) now_ms: i64,
}
