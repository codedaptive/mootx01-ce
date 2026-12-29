use corpus_kit::CorpusContentEngine;
use locus_kit::estate::Estate;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) struct WingLexiconWork {
    pub(crate) owed: Vec<String>,
    pub(crate) estate: Estate,
    pub(crate) corpus: Option<Arc<CorpusContentEngine>>,
    pub(crate) budget: usize,
    pub(crate) held: HashMap<String, (String, usize)>,
    pub(crate) now_millis: i64,
}
