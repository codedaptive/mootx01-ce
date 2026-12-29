// corpus_evidence.rs: `CorpusEvidence`, the range evidence of a standalone passage hit.

/// Range evidence for a standalone passage hit. Never changes result
/// identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusEvidence {
    pub passage_id: String,
    pub utf8_start: usize,
    pub utf8_length: usize,
}
