/// One routed entry: the span (an index into the record's spans) and the
/// finding Tiny renders on it. Swift: `FactRoutedFinding`.
#[derive(Debug, Clone, PartialEq)]
pub struct FactRoutedFinding {
    pub span: usize,
    pub finding: crate::FactTemplateFinding,
}
