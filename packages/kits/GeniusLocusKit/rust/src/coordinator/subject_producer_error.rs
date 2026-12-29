//! `SubjectProducerError`: How a producer fails on one drawer, which decides what the sweep does
//! next.

/// How a producer fails on one drawer, which decides what the sweep does
/// next. A guardrail refusal on one drawer must not pin the whole lane to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubjectProducerError {
    /// The producer will never produce a subject for THIS content. The
    /// sweep marks the drawer refused for the producer's pipeline and
    /// moves on.
    Refused(String),
    /// The producer cannot answer right now. The sweep stops at this drawer
    /// and does not mark it (the drawers before it in the batch keep their
    /// answers), and starts a five-minute lane wait: sweeps before it ends
    /// return a zero report without asking the producer, and the lane
    /// detail shows the reason until a later sweep is not answered
    /// `Unavailable`.
    Unavailable(String),
}

impl std::fmt::Display for SubjectProducerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SubjectProducerError::Refused(reason) => write!(f, "refused: {reason}"),
            SubjectProducerError::Unavailable(reason) => write!(f, "unavailable: {reason}"),
        }
    }
}
