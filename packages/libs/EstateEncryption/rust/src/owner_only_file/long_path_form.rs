//! The long-path form of a Windows path, as UTF-16 with no trailing NUL: the
//! form the owner-only calls open (past MAX_PATH, as std's own opens do) and
//! the form a handle's final path is compared with. Plain slice matching, so
//! it is unit-tested on every platform; only Windows builds call it.

const BACKSLASH: u16 = 0x5C;
const QUESTION: u16 = 0x3F;
const DOT: u16 = 0x2E;

/// `wide` (an absolute path, UTF-16, no NUL) in its long-path form: a
/// verbatim (`\\?\`) or device (`\\.\`) path is kept as it is, a UNC path
/// (`\\server\share\…`) becomes `\\?\UNC\server\share\…`, and any other path
/// gets `\\?\` in front (`\\?\C:\…`).
pub(crate) fn long_path_form(wide: &[u16]) -> Vec<u16> {
    let (prefix, rest): (&str, &[u16]) = match wide {
        [BACKSLASH, BACKSLASH, QUESTION | DOT, BACKSLASH, ..] => ("", wide),
        [BACKSLASH, BACKSLASH, rest @ ..] => (r"\\?\UNC\", rest),
        _ => (r"\\?\", wide),
    };
    prefix.encode_utf16().chain(rest.iter().copied()).collect()
}
