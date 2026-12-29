pub(super) fn powershell_output(bytes: &[u8]) -> String {
    let body = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    String::from_utf8_lossy(body).trim().to_string()
}

#[cfg(test)]
#[path = "powershell_output_tests.rs"]
mod tests;
