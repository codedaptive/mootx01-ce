//! Inherent impl of `DecisionRejectReason`.

use super::DecisionRejectReason;

impl DecisionRejectReason {
    /// Wire spelling.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PronounEntity => "pronoun_entity",
            Self::UnregisteredDimension => "unregistered_dimension",
            Self::ParseAmbiguous => "parse_ambiguous",
            Self::QuotedSpan => "quoted_span",
            Self::HypotheticalMarker => "hypothetical_marker",
            Self::MultipleEquals => "multiple_equals",
            Self::NoGrammarMatch => "no_grammar_match",
        }
    }
}
