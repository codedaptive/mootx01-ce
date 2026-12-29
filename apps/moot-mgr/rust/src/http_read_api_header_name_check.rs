//! The header-name check `read_request` applies to every header line that has a colon: a head whose name is not a token gets no response.

/// True when `name` is an RFC 9110 token (section 5.6.2): non-empty, and every
/// character a tchar, that is an ASCII letter or digit or one of
/// ``! # $ % & ' * + - . ^ _ ` | ~``. Anything else (SP, U+00A0, a delimiter such
/// as `(` `@` `/` `"` `:`, or any non-ASCII character) makes the name a non-token.
pub(super) fn is_token(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c))
}
