//! `iso8601_flex`: a drawer's epoch-millisecond instant as ISO8601 UTC.

use super::iso8601_utc;

/// Renders a drawer's epoch-millisecond instant as ISO8601 UTC at second precision.
/// Euclidean division floors subsecond instants, including those before the epoch.
pub fn iso8601_flex(epoch: i64) -> String {
    iso8601_utc(epoch.div_euclid(1000))
}
