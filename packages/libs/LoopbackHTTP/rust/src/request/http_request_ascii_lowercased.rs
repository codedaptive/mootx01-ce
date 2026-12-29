use super::HTTPRequest;

impl HTTPRequest {
    pub(crate) fn ascii_lowercased(c: char) -> char {
        c.to_ascii_lowercase()
    }
}
