/// A model package id: 1..=128 characters of `a-z 0-9 . _ -`, starting with a
/// letter or digit, so it is one path component and never `.` or `..`.
pub fn is_model_package_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    (1..=128).contains(&bytes.len())
        && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        && bytes.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-'))
}
