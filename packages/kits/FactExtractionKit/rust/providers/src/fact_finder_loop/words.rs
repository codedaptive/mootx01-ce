//! The loop's first step: the words of the memory's text.
use super::FactFinderLoopWord;

/// The maximal runs outside space, tab, LF and CR.
pub fn words(text: &str) -> Vec<FactFinderLoopWord> {
    let mut out = Vec::new();
    let mut start = None;
    let mut end = 0;
    for (index, c) in text.chars().enumerate() {
        end = index + 1;
        if matches!(c, ' ' | '\t' | '\n' | '\r') {
            if let Some(start) = start.take() {
                out.push(FactFinderLoopWord { start, end: index });
            }
        } else if start.is_none() {
            start = Some(index);
        }
    }
    out.extend(start.map(|start| FactFinderLoopWord { start, end }));
    out
}
