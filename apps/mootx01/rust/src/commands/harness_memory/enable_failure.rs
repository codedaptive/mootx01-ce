#[derive(Debug, PartialEq)]
pub enum EnableFailure {
    Refused,
    Failed(String),
}
