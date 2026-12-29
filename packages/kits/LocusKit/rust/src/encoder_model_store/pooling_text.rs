use super::Pooling;

impl Pooling {
    /// The stored text form ("mean" | "cls").
    pub fn as_str(self) -> &'static str {
        match self {
            Pooling::Mean => "mean",
            Pooling::Cls => "cls",
        }
    }

    /// Parse the stored text form; `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "mean" => Some(Pooling::Mean),
            "cls" => Some(Pooling::Cls),
            _ => None,
        }
    }
}
