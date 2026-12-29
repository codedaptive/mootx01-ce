#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactTemplateSourceSpan {
    pub text: String,
    pub start_scalar: usize,
    pub end_scalar: usize,
}
