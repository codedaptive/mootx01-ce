use crate::is_digest::is_digest;

/// Whether `value` is a well-formed weights ID: `<name>@<sha256>`, the
/// identity of the exact weights a package carries, digest included.
/// The name is 1..=200 characters of `A-Z a-z 0-9 . _ - / +`; the digest is 64
/// lowercase hex characters.
pub fn is_valid_weights_id(value: &str) -> bool {
    let Some(at) = value.rfind('@') else { return false };
    let (name, digest) = (&value[..at], &value[at + 1..]);
    (1..=200).contains(&name.chars().count())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/' | '+'))
        && is_digest(digest)
}
