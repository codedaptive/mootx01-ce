// fdc_code_language/fenced_code_hint.rs — FencedCodeHint, what a code fence's info string names.

use super::FdcCodeLanguage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FencedCodeHint {
    Language(FdcCodeLanguage),
    Operational,
    Unknown,
}
