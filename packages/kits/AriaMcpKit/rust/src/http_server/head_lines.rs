//! [`head_lines`]: splits an HTTP/1.1 request head into its request line and header pairs,
//! refusing a malformed head as the Swift twin `HTTPServer.legacyCollapsedRequest` does.

/// Split `head` (the header text through and including CRLF CRLF) into the
/// request line and, for each header line before the first empty line that
/// contains a `:`, the pair `(name, value)`: `name` untrimmed, `value` the raw
/// text after the first `:`. Lines without a `:` are skipped.
///
/// Matches the Swift port's `HTTPServer.legacyCollapsedRequest` on the head's
/// shape; its Content-Length refusals are in `content_length::content_length`.
/// `None` refuses the head when:
/// - a CR or LF stands outside a CRLF pair anywhere, request line included, so a
///   peer that ends lines at a bare one cannot see a different header set;
/// - a header line starts with SP or HTAB (obs-fold, RFC 9112 §5.2), colon or not;
/// - a field name is empty, ends in SP or HTAB (RFC 9112 §5.1), or is not an
///   RFC 9110 token (§5.1). The token rule covers SP or HTAB at the end; that case
///   is named for the reader.
pub(super) fn head_lines(head: &str) -> Option<(&str, Vec<(&str, &str)>)> {
    let mut lines = crlf_lines(head)?.into_iter();
    let request_line = lines.next()?;
    let mut headers = Vec::new();
    for line in lines.take_while(|line| !line.is_empty()) {
        if line.starts_with([' ', '\t']) {
            return None;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.is_empty() || name.ends_with([' ', '\t']) || !name.chars().all(is_tchar) {
            return None;
        }
        headers.push((name, value));
    }
    Some((request_line, headers))
}

/// The head's lines without their CRLF: every piece split at LF but the last
/// must end in its pair's CR and hold no other CR. `None` otherwise.
fn crlf_lines(head: &str) -> Option<Vec<&str>> {
    let mut pieces: Vec<&str> = head.split('\n').collect();
    pieces.pop();
    pieces
        .into_iter()
        .map(|piece| piece.strip_suffix('\r').filter(|line| !line.contains('\r')))
        .collect()
}

/// An RFC 9110 `tchar`: ASCII alphanumeric or one of ``!#$%&'*+-.^_`|~``.
fn is_tchar(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c)
}
