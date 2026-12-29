// fdc_runtime/fdc_content_kind.rs — FdcContentKind, text or code content.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FdcContentKind {
    Text,
    Code,
}
