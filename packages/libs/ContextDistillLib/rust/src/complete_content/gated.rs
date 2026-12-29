//! The gate that keeps a transform only when it lowers the token count.

use super::counter::Counter;

pub(super) fn gated(source: &str, candidate: String, count: &Counter<'_>) -> String {
    if count(&candidate) < count(source) {
        candidate
    } else {
        source.into()
    }
}
