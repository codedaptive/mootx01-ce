//! Line splitting and line-shape tests used by `groups`.

use crate::python_text::{is_python_whitespace, py_ignorecase_eq};
use super::char_classes::{decimal, word};

pub(super) fn trim(s: &[char]) -> &[char] {
    let a = s.iter().position(|c| !is_python_whitespace(*c)).unwrap_or(s.len());
    let b = s.iter().rposition(|c| !is_python_whitespace(*c)).map_or(a, |i| i + 1);
    &s[a..b]
}

pub(super) fn lines(s: &[char]) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    let mut a = 0;
    let mut i = 0;
    while i < s.len() {
        if matches!(
            s[i],
            '\n' | '\r'
                | '\u{b}'
                | '\u{c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            if s[i] == '\r' && s.get(i + 1) == Some(&'\n') {
                i += 1;
            }
            result.push((a, i + 1));
            a = i + 1;
        }
        i += 1;
    }
    if a < s.len() {
        result.push((a, s.len()));
    }
    result
}

pub(super) fn unnewline(s: &[char]) -> &[char] {
    let end = s
        .iter()
        .rposition(|c| *c != '\r' && *c != '\n')
        .map_or(0, |i| i + 1);
    &s[..end]
}

pub(super) fn indent3(s: &[char]) -> Option<&[char]> {
    let n = s.iter().take_while(|c| **c == ' ').count();
    if n > 3 {
        None
    } else {
        Some(&s[n..])
    }
}

pub(super) fn marker(s: &[char]) -> Option<(char, usize, &[char])> {
    let s = indent3(s)?;
    let c = *s.first()?;
    if c != '`' && c != '~' {
        return None;
    }
    let n = s.iter().take_while(|x| **x == c).count();
    if n < 3 {
        None
    } else {
        Some((c, n, &s[n..]))
    }
}

pub(super) fn heading(s: &[char]) -> Option<usize> {
    let s = indent3(s)?;
    let n = s.iter().take_while(|c| **c == '#').count();
    if (1..=6).contains(&n) && s.get(n).is_some_and(|c| is_python_whitespace(*c)) {
        Some(n)
    } else {
        None
    }
}

pub(super) fn is_list(s: &[char]) -> bool {
    let s = &s[s.iter().position(|c| !is_python_whitespace(*c)).unwrap_or(s.len())..];
    if s.is_empty() {
        return false;
    }
    let n = if matches!(s[0], '-' | '+' | '*') {
        1
    } else {
        let n = s.iter().take_while(|c| decimal(**c)).count();
        if n == 0 || !s.get(n).is_some_and(|c| matches!(c, '.' | ')')) {
            return false;
        }
        n + 1
    };
    s.get(n).is_some_and(|c| is_python_whitespace(*c))
}

pub(super) fn phrase_at(s: &[char], at: usize, phrase: &str) -> Option<usize> {
    let mut i = at;
    for c in phrase.chars() {
        if c == ' ' {
            let start = i;
            while i < s.len() && is_python_whitespace(s[i]) {
                i += 1;
            }
            if start == i {
                return None;
            }
        } else {
            if !py_ignorecase_eq(*s.get(i)?, c) {
                return None;
            }
            i += 1;
        }
    }
    if s.get(i).is_some_and(|c| word(*c)) {
        None
    } else {
        Some(i)
    }
}
