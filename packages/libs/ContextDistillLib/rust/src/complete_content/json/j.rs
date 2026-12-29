//! The ordered JSON value tree.

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum J {
    Object(Vec<(String, J)>),
    Array(Vec<J>),
    String(String),
    Scalar(String),
}
