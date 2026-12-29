pub(super) fn server_error_text(code: &str, message: &str) -> String {
    if code.starts_with("22") || code.starts_with("23") {
        format!("SQLSTATE {code} (message withheld: it can quote row values)")
    } else {
        message.to_string()
    }
}
