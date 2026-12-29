use locus_kit::estate::Estate;

pub(crate) struct FactsBackfillWork {
    pub(crate) estate: Estate,
    pub(crate) after: Option<String>,
    pub(crate) page_size: usize,
    pub(crate) now_ms: i64,
}
