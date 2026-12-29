// CandidatePick: how the cross-encoder stage takes its pool from the candidate rows.

/// How the cross-encoder stage takes its pool from the candidate rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CandidatePick {
    /// The frame-admissible rows by the raw score (`final` before
    /// normalisation), higher first, ties by id ascending. The default.
    Score,
    /// The frame-admissible rows by each row's best rank in any lane, ties by
    /// id ascending: rank 1 of every lane, then rank 2, and so on.
    Legacy,
}

impl CandidatePick {
    /// Both picks, in order.
    pub const ALL: [CandidatePick; 2] = [Self::Score, Self::Legacy];
    /// The values, as refusals quote them.
    pub const SPELLED_LIST: &'static str = "score or legacy";

    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Score => "score",
            Self::Legacy => "legacy",
        }
    }

    /// The pick `text` spells exactly, or `None`.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pick| pick.as_str() == text)
    }
}
