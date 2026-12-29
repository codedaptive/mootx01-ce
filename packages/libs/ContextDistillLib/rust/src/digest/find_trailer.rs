//! The trailer search shared by `split_enrichment` and `find_trailer_pub`.

pub(super) fn find_trailer(text: &str) -> Option<(usize, String)> {
    // The pattern `(?P<trailer>\s+\(\*\[\s.*?\s\]\*\))\s*$` (re.DOTALL) requires:
    //   1. Leading `\s+` (whitespace run before the trailer)
    //   2. Literal `(*[`
    //   3. One whitespace char `\s` (interior open)
    //   4. Any chars including newlines `.*?` (non-greedy)
    //   5. One whitespace char `\s` (interior close)
    //   6. Literal `]*)`
    //   7. Trailing `\s*$`
    //
    // Strategy: strip trailing whitespace to find content_end, verify the final
    // `]*)` and its preceding interior `\s`, then scan forward for the leftmost
    // valid `(*[` preceded by `\s+`. DOTALL allows any intervening characters,
    // including newlines and other candidates, before that final close.
    let chars: Vec<char> = text.chars().collect();

    // 1. Find content_end (strip trailing whitespace).
    let content_end = crate::python_text::py_rstrip(&chars).len();
    if content_end < 9 {
        // Minimum valid trailer: " (*[  ]*)" needs two distinct interior spaces.
        return None;
    }
    // Verify `]*)` at content_end-3..content_end
    if chars[content_end - 3] != ']'
        || chars[content_end - 2] != '*'
        || chars[content_end - 1] != ')'
    {
        return None;
    }
    // Verify `\s` just before `]` (interior closing whitespace)
    let just_before_close = content_end - 4;
    if !crate::python_text::is_python_whitespace(chars[just_before_close]) {
        return None;
    }
    // Index of the closing `\s`, not part of the preceding `.*?` span. The
    // opening `\s` must be strictly before it: the two regex tokens cannot overlap.
    let closing_ws_pos = content_end - 4;

    // 2. Search forward for the first valid `(*[` with interior `\s` after it.
    for bracket_pos in 2..closing_ws_pos {
        if chars[bracket_pos] != '['
            || chars[bracket_pos - 1] != '*'
            || chars[bracket_pos - 2] != '('
        {
            continue;
        }
        let open_paren_pos = bracket_pos - 2;

        // Verify a distinct opening `\s` immediately after `[`.
        if bracket_pos + 1 >= closing_ws_pos
            || !crate::python_text::is_python_whitespace(chars[bracket_pos + 1])
        {
            continue;
        }

        if open_paren_pos == 0
            || !crate::python_text::is_python_whitespace(chars[open_paren_pos - 1])
        {
            continue;
        }

        // Find the leftmost start of the contiguous leading whitespace run.
        let mut ws_start = open_paren_pos - 1;
        while ws_start > 0 && crate::python_text::is_python_whitespace(chars[ws_start - 1]) {
            ws_start -= 1;
        }

        // The raw trailer group includes leading \s+ but excludes trailing \s*.
        let trailer_text: String = chars[ws_start..content_end].iter().collect();
        return Some((ws_start, trailer_text));
    }
    None
}
