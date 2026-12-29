//! `CandidateRowData::new`, the minimal row constructor.

use super::CandidateRowData;

impl CandidateRowData {
    /// Construct a minimal S1 candidate row (all optional extensions absent).
    pub fn new(
        id: impl Into<String>,
        subject: Option<impl Into<String>>,
        best_span: Option<impl Into<String>>,
        ssc_facts: Option<impl Into<String>>,
        event_time: impl Into<String>,
        score: Option<f64>,
    ) -> Self {
        Self {
            id: id.into(),
            subject: subject.map(|s| s.into()),
            best_span: best_span.map(|s| s.into()),
            span_text: None,
            ssc_facts: ssc_facts.map(|s| s.into()),
            event_time: event_time.into(),
            score,
            room: None,
            retrieval_source: None,
            distilled: None,
            representation: None,
            tier: None,
            estate_id: None,
            content: None,
            extents: None,
            exemplars: None,
        }
    }
}
