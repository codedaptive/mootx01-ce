use super::HTTPRequest;

impl HTTPRequest {
    pub fn bearer_token(&self) -> Option<String> {
        let mut scalars = self.headers.get("authorization")?.chars();
        for expected in "bearer ".chars() {
            if scalars.next().map(Self::ascii_lowercased) != Some(expected) {
                return None;
            }
        }
        Some(scalars.as_str().trim_matches(&Self::HEADER_OWS[..]).to_string())
    }
}
