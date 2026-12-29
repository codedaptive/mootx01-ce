// fdc_code_language/detect_code_language.rs — detect_code_language, from a fence or the weighted signals.

use super::{fenced_hint, FdcCodeLanguage, FencedCodeHint, DEFINITIONS};

pub fn detect_code_language(text: &str) -> Option<FdcCodeLanguage> {
    match fenced_hint(text) {
        Some(FencedCodeHint::Language(language)) => return Some(language),
        Some(FencedCodeHint::Operational) => return None,
        Some(FencedCodeHint::Unknown) | None => {}
    }

    let lowered = text.to_lowercase();
    let scores: Vec<usize> = DEFINITIONS
        .iter()
        .map(|definition| {
            definition
                .signals
                .iter()
                .fold(0, |score, (signal, weight)| {
                    score + usize::from(lowered.contains(signal)) * weight
                })
        })
        .collect();
    let maximum = scores.iter().copied().max()?;
    if maximum < 3 || scores.iter().filter(|score| **score == maximum).count() != 1 {
        return None;
    }
    let index = scores.iter().position(|score| *score == maximum)?;
    Some(DEFINITIONS[index].language)
}
