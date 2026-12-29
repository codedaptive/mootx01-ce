//! Whitespace-delimited units of a text with their spans.

use crate::python_text::is_python_whitespace;
use super::evidence_span::EvidenceSpan;

pub(super) struct Unit { pub(super) text: String, pub(super) span: EvidenceSpan }

pub(super) fn units(text: &str) -> Vec<Unit> {
    let chars: Vec<(usize,char)> = text.char_indices().collect();
    let mut output=Vec::new(); let mut i=0;
    while i<chars.len() {
        if is_python_whitespace(chars[i].1) { i+=1; continue; }
        let start=i;
        while i<chars.len() && !is_python_whitespace(chars[i].1) { i+=1; }
        let byte_start=chars[start].0;
        let byte_end=chars.get(i).map(|value|value.0).unwrap_or(text.len());
        output.push(Unit { text:text[byte_start..byte_end].into(),
            span:EvidenceSpan::new(start,i,byte_start,byte_end) });
    }
    output
}
