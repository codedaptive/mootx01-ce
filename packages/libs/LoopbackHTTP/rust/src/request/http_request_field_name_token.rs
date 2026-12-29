use super::HTTPRequest;

impl HTTPRequest {
    pub fn is_field_name_token(name: &str) -> bool {
        !name.is_empty() && name.chars().all(is_tchar)
    }
}

fn is_tchar(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c)
}
