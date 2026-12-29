use super::HTTPRequest;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HTTPReadOutcome {
    Request(HTTPRequest),
    Refused { status: u16 },
    Closed,
}
