//! `py_splitlines`: Python `str.splitlines()` without line ends.

/// Python str.splitlines(keepends=False); CRLF is one break, U+001F is not.
pub(crate) fn py_splitlines(chars: &[char]) -> Vec<&[char]> {
    let mut output = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        if matches!(chars[i] as u32,
            0x0A | 0x0B | 0x0C | 0x0D | 0x1C | 0x1D | 0x1E | 0x85 | 0x2028 | 0x2029)
        {
            output.push(&chars[start..i]);
            if chars[i] == '\r' && chars.get(i + 1) == Some(&'\n') {
                i += 1;
            }
            start = i + 1;
        }
        i += 1;
    }
    if start < chars.len() {
        output.push(&chars[start..]);
    }
    output
}
