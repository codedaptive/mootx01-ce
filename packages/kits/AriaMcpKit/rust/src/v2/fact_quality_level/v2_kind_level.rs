/// One kind's level and where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2KindLevel {
    pub kind: String,
    /// The level in force for the next extractor build: the row when it names
    /// a level, else the default.
    pub level: String,
    /// `setting`, `default`, or `refused` (the row names no level).
    pub origin: &'static str,
}
