// lexical_index_text.rs: `lexical_index_text`, the text a record's BM25 document is tokenised from.

use super::*;

/// The text a whole-content record's BM25 document is tokenised from: the
/// verbatim canonical text plus its `ssc_facts` supplement
/// (`ssc_facts::lexical_supplement`, CORPUSKIT_INTERFACE § ssc_facts). The
/// supplement affects keyword tokenisation only; the payload stays the
/// verbatim record text. Every keyword writer composes the text here: the
/// per-record path (`replace_units`), the drain, the bulk reindex
/// (`index_whole_content_batch`) and the keyword-only reindex
/// (`reindex_keywords`).
pub fn lexical_index_text(record: &CorpusContentRecord) -> String {
    format!("{}{}", record.text, crate::ssc_facts::lexical_supplement(record.ssc_facts.as_deref()))
}
