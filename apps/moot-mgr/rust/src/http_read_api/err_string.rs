//! `err_string`: a manager error as the read API's 500 reason.

/// Stringify a manager error for the read-API 500 path.
pub(super) fn err_string<E: std::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}
