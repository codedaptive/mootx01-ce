use super::FactSourceSpan;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactSourceChunk {
    pub text: String,
    pub span: FactSourceSpan,
}
