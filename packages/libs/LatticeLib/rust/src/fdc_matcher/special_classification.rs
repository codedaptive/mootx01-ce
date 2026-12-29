// fdc_matcher/special_classification.rs — special_classification, the code and shell checks run before scoring.

use super::{
    CODE_LIKE_SIGNALS, SHELL_COMMAND_STARTS, SOURCE_DECLARATION_MODIFIERS, SOURCE_DECLARATION_STARTS,
};

pub(super) fn special_classification(text: &str) -> Option<&'static str> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lowered = trimmed.to_ascii_lowercase();

    if crate::fdc_code_language::detect_code_language(trimmed).is_some() {
        return Some("005");
    }
    if matches!(
        crate::fdc_code_language::fenced_hint(trimmed),
        Some(crate::fdc_code_language::FencedCodeHint::Operational)
    ) {
        return Some("000");
    }

    if lowered.contains("#!/")
        || lowered.contains(".git/")
        || lowered.contains("index.lock")
        || lowered.contains("read_signal")
    {
        return Some("000");
    }

    let lines: Vec<&str> = trimmed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut command_line_count = 0usize;
    for line in &lines {
        let mut command_text = line.trim_start();
        while let Some(first) = command_text.chars().next() {
            if "$#>%".contains(first) || first.is_whitespace() {
                command_text = command_text[first.len_utf8()..].trim_start();
            } else {
                break;
            }
        }
        let first = command_text.split_whitespace().next().unwrap_or("");
        let command = first
            .trim_matches(|c: char| !c.is_ascii_alphanumeric())
            .to_ascii_lowercase();
        if SHELL_COMMAND_STARTS.contains(&command.as_str()) {
            command_line_count += 1;
        }
    }
    if command_line_count >= 2 || (command_line_count == 1 && lines.len() <= 6) {
        return Some("000");
    }
    if crate::fdc_code_language::fenced_hint(trimmed).is_some() {
        return Some("005");
    }

    let declaration_line_count = lines
        .iter()
        .filter(|line| {
            let lowered_line = line.to_ascii_lowercase();
            let mut words = lowered_line.split_whitespace().peekable();
            while words.peek().is_some_and(|word| {
                let modifier = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
                SOURCE_DECLARATION_MODIFIERS.contains(&modifier)
            }) {
                words.next();
            }
            let body = words.collect::<Vec<_>>().join(" ");
            if !SOURCE_DECLARATION_STARTS
                .iter()
                .any(|prefix| body.starts_with(prefix))
            {
                return false;
            }
            let declarator_needs_syntax = body.starts_with("let ")
                || body.starts_with("var ")
                || body.starts_with("const ");
            let function_needs_syntax =
                body.starts_with("func ") || body.starts_with("function ");
            (!declarator_needs_syntax || line.contains(':') || line.contains('='))
                && (!function_needs_syntax || line.contains('('))
        })
        .count();
    if declaration_line_count >= 2 {
        return Some("005");
    }

    let signal_count = CODE_LIKE_SIGNALS
        .iter()
        .filter(|signal| lowered.contains(**signal))
        .count();
    if signal_count >= 3 {
        return Some("005");
    }

    let non_whitespace_count = trimmed.chars().filter(|c| !c.is_whitespace()).count();
    if non_whitespace_count == 0 {
        return None;
    }
    let symbol_count = trimmed
        .chars()
        .filter(|c| "{}[]();=$|/\\<>".contains(*c))
        .count();
    let code_like = lines.len() >= 2
        && signal_count >= 2
        && (symbol_count as f64 / non_whitespace_count as f64) > 0.08;
    code_like.then_some("005")
}
