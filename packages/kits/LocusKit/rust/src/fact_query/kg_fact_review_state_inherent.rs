use super::*;

impl KGFactReviewState {
    /// Whether `fact` is in this state.
    pub fn contains(self, fact: &KGFact) -> bool {
        fact.is_provisional() == (self == Self::Provisional)
    }
    /// The wire name: `provisional` or `accepted`.
    pub fn as_str(self) -> &'static str {
        match self { Self::Provisional => "provisional", Self::Accepted => "accepted" }
    }
    /// The state a wire name names, or `None`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name { "provisional" => Some(Self::Provisional), "accepted" => Some(Self::Accepted), _ => None }
    }
}
