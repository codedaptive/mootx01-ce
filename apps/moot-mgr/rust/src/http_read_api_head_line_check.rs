//! The head-line check `read_request` applies to every request head before parsing it, so a head that LoopbackHTTP's hardened read refuses gets no response here either.

/// True when `head` (the text before the first CRLFCRLF) has a malformed line:
/// a bare CR or LF in any line (only CRLF ends a line, so a proxy cannot split the
/// head differently), a header line starting with SP or HTAB (obs-fold, RFC 9112
/// §5.2), or a header line whose colon has an empty name before it (RFC 9110
/// §5.1) or SP or HTAB right before it (RFC 9112 §5.1). A header line with no
/// colon is not malformed here.
pub(super) fn has_malformed_head_line(head: &str) -> bool {
    head.split("\r\n").enumerate().any(|(index, line)| {
        line.contains(['\r', '\n'])
            || (index > 0
                && (line.starts_with([' ', '\t'])
                    || line
                        .split_once(':')
                        .is_some_and(|(name, _)| name.is_empty() || name.ends_with([' ', '\t']))))
    })
}
