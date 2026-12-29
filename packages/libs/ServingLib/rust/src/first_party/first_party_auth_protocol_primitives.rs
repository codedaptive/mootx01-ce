use super::first_party_auth_protocol::FirstPartyAuthProtocol;

impl FirstPartyAuthProtocol {
    pub fn constant_time_equals(lhs: &[u8], rhs: &[u8]) -> bool {
        if lhs.len() != rhs.len() {
            return false;
        }
        lhs.iter()
            .zip(rhs)
            .fold(0u8, |difference, (left, right)| difference | (left ^ right))
            == 0
    }
}
