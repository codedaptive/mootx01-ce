/// One routed template of a record. Swift: `FactRoutedTemplate`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRoutedTemplate {
    pub template: String,
    /// 1, 2 or 3.
    pub bin: u8,
    /// bins mode: the trusted byte (bins 1 and 2) or the best alternative's
    /// margin byte - cut byte (bin 3). curves mode: the best `L_t + L_a`
    /// (bin 1), `L_t` (bin 2) or the best alternative's `L` (bin 3).
    pub sort: i64,
    /// The index, in the record's spans, of the span giving the trusted
    /// variant's highest probability for the template (the first on ties).
    pub trusted_span: Option<usize>,
}
