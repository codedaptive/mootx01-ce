pub struct FirstPartyAuthProtocol;

impl FirstPartyAuthProtocol {
    pub const AUTHORIZATION_HEADER: &'static str = "authorization";

    pub const CONTENT_TYPE: &'static str = "application/json";

    pub const REQUEST_METHOD: &'static str = "POST";

    pub fn is_exact_content_type(raw: &str) -> bool {
        raw.trim_matches([' ', '\t']).to_lowercase() == Self::CONTENT_TYPE
    }
}
