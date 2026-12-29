//! `scan_diagram_re`: the scanner for Python `DIAGRAM_RE`.

use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 23. DIAGRAM_RE
//
// Python: re.compile(r"[─-╿]|(?:--?>|==>|<--?)")
//
// 7 matches on the corpus: all `->` in one row.

/// Scanner for DIAGRAM_RE.
///
/// Python pattern: `[─-╿]|(?:--?>|==>|<--?)`
///
/// Two alternatives:
/// 1. Box-drawing characters U+2500–U+257F.
/// 2. ASCII arrow sequences: `->`, `-->`, `==>`, `<-`, `<--`.
///
/// Note: `--?>` = `-` + `-?` + `>` = `->` or `-->`.
/// `<--?` = `<` + `--?` = `<-` or `<--`.
///
/// No capturing groups.
pub fn scan_diagram_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut results = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // Alternative 1: box-drawing U+2500–U+257F
        if c >= '\u{2500}' && c <= '\u{257f}' {
            results.push(ScannerMatch::new(i, i + 1, &chars));
            i += 1;
            continue;
        }
        // Alternative 2: arrow sequences
        // `->` or `-->`
        if c == '-' {
            if i + 1 < chars.len() && chars[i + 1] == '>' {
                results.push(ScannerMatch::new(i, i + 2, &chars));
                i += 2;
                continue;
            }
            if i + 2 < chars.len() && chars[i + 1] == '-' && chars[i + 2] == '>' {
                results.push(ScannerMatch::new(i, i + 3, &chars));
                i += 3;
                continue;
            }
        }
        // `==>`
        if c == '=' && i + 2 < chars.len() && chars[i + 1] == '=' && chars[i + 2] == '>' {
            results.push(ScannerMatch::new(i, i + 3, &chars));
            i += 3;
            continue;
        }
        // `<-` or `<--`
        if c == '<' {
            if i + 1 < chars.len() && chars[i + 1] == '-' {
                if i + 2 < chars.len() && chars[i + 2] == '-' {
                    results.push(ScannerMatch::new(i, i + 3, &chars));
                    i += 3;
                } else {
                    results.push(ScannerMatch::new(i, i + 2, &chars));
                    i += 2;
                }
                continue;
            }
        }
        i += 1;
    }
    results
}
