//! `groups`: the passage grouping pass. One function, kept whole: splitting it would change its logic.

use crate::python_text::is_python_whitespace;
use super::line_helpers::{heading, indent3, is_list, lines, marker, phrase_at, trim, unnewline};
use super::char_classes::word;

pub(super) fn groups(s: &[char]) -> Vec<[usize; 2]> {
    if s.is_empty() {
        return vec![];
    }
    let whole = || vec![[0, s.len()]];
    let positional = [
        "above",
        "below",
        "aforementioned",
        "latter",
        "former",
        "preceding",
        "following",
        "previous section",
        "previous paragraph",
        "previous item",
        "next section",
        "next paragraph",
        "next item",
    ];
    if (0..s.len()).any(|i| {
        (i == 0 || !word(s[i - 1])) && positional.iter().any(|p| phrase_at(s, i, p).is_some())
    }) {
        return whole();
    }
    let mut blocks = Vec::new();
    let mut start = None;
    let mut end = 0;
    let mut fence = None;
    for (a, b) in lines(s) {
        let content = unnewline(&s[a..b]);
        if start.is_none() && !trim(content).is_empty() {
            start = Some(a);
        }
        if let Some((ch, minimum)) = fence {
            if let Some((c, n, suffix)) = marker(content) {
                if c == ch && n >= minimum && suffix.iter().all(|c| matches!(c, ' ' | '\t')) {
                    fence = None;
                }
            }
        } else if let Some((c, n, suffix)) = marker(content) {
            if c == '`' && suffix.contains(&'`') {
                return whole();
            }
            fence = Some((c, n));
        }
        if !trim(content).is_empty() || fence.is_some() {
            end = b;
        } else if let Some(a) = start.take() {
            blocks.push([a, end]);
        }
    }
    if fence.is_some() {
        return whole();
    }
    if let Some(a) = start {
        blocks.push([a, end]);
    }
    if blocks.is_empty() {
        return whole();
    }
    let mut result: Vec<[usize; 2]> = Vec::new();
    let mut section = None;
    let mut attach = false;
    let mut prior_list = false;
    for [a, b] in blocks {
        let text = unnewline(&s[a..b]);
        let b = a + text.len();
        let first_end = text
            .iter()
            .position(|c| {
                matches!(
                    c,
                    '\n' | '\r'
                        | '\u{b}'
                        | '\u{c}'
                        | '\u{1c}'
                        | '\u{1d}'
                        | '\u{1e}'
                        | '\u{85}'
                        | '\u{2028}'
                        | '\u{2029}'
                )
            })
            .unwrap_or(text.len());
        let first = &text[..first_end];
        let stripped = trim(first);
        if [
            "unless",
            "however",
            "except",
            "only if",
            "this",
            "it",
            "they",
            "according to",
            "quoted from",
            "source",
            "attribution",
        ]
        .iter()
        .any(|p| phrase_at(stripped, 0, p).is_some())
        {
            return whole();
        }
        if [
            "user",
            "assistant",
            "system",
            "human",
            "agent",
            "question",
            "answer",
            "q",
            "a",
        ]
        .iter()
        .any(|p| {
            phrase_at(stripped, 0, p).is_some_and(|i| trim(&stripped[i..]).first() == Some(&':'))
        }) {
            return whole();
        }
        // Python (?m) uses LF only, unlike str.splitlines().
        if text.split(|c| *c == '\n').any(|line| {
            indent3(line).is_some_and(|line| {
                if !line.first().is_some_and(|c| matches!(c, '=' | '-')) {
                    return false;
                }
                let n = line.iter().take_while(|c| **c == line[0]).count();
                n >= 3 && line[n..].iter().all(|c| is_python_whitespace(*c))
            })
        }) {
            return whole();
        }
        let level = heading(first);
        let list = is_list(first);
        let in_section = section.is_some_and(|sl| level.map_or(true, |l| l > sl));
        let indented = first.starts_with(&[' ', ' ', ' ', ' ']) || first.starts_with(&['\t']);
        if !result.is_empty() && (attach || in_section || indented || (prior_list && list)) {
            result.last_mut().unwrap()[1] = b;
        } else {
            result.push([a, b]);
        }
        if level.is_some() && !in_section {
            section = level;
        }
        let label = trim(text);
        let label = &label[..label
            .iter()
            .rposition(|c| !matches!(c, '*' | '_'))
            .map_or(0, |i| i + 1)];
        let t = trim(text);
        attach = trim(label).last() == Some(&':')
            || (!text.contains(&'\n')
                && t.len() >= 5
                && ((t.starts_with(&['*', '*']) && t.ends_with(&['*', '*']))
                    || (t.starts_with(&['_', '_']) && t.ends_with(&['_', '_']))));
        prior_list = list;
    }
    result
}
