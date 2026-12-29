use rusqlite::config::DbConfig;
use rusqlite::Connection;

use crate::sqlite::{busy_timeout_failure, busy_timeout_of, disable_double_quoted_strings, map_sql_err};
use crate::StorageResult;

pub(super) fn configure_held_connection(conn: &Connection, busy_secs: f64) -> StorageResult<()> {
    disable_double_quoted_strings(conn)?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
        .map_err(|e| map_sql_err(e, "<sqlite config>"))?;
    conn.busy_timeout(busy_timeout_of(busy_secs))
        .map_err(busy_timeout_failure)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The busy timeout every port applies: a value that is not a positive
    /// number (zero, negative, NaN, -infinity) is no wait; at or past
    /// `i32::MAX` milliseconds (+infinity included) it is `i32::MAX`; anything
    /// else is truncated to whole milliseconds, as the Swift port's
    /// `busyTimeoutMilliseconds` does (twin: `millisecondsClampWithoutTrapping`).
    #[test]
    fn milliseconds_clamp_without_trapping() {
        let ms = |secs: f64| busy_timeout_of(secs).as_millis();
        let ceiling = i32::MAX as u128;
        for no_wait in [0.0, -0.0, -1.0, f64::NAN, f64::NEG_INFINITY, 0.0009] {
            assert_eq!(ms(no_wait), 0, "{no_wait} seconds is no wait");
        }
        for clamped in [f64::INFINITY, 1e300, 2_147_484.0] {
            assert_eq!(ms(clamped), ceiling, "{clamped} seconds clamps to i32::MAX milliseconds");
        }
        assert_eq!(ms(5.0), 5_000);
        assert_eq!(ms(0.25), 250);
        assert_eq!(ms(0.0019), 1, "the fraction of a millisecond is dropped");
        assert_eq!(ms(2_147_483.0), 2_147_483_000, "just under the ceiling is kept");
        // The Swift twin's values, with its expected results.
        assert_eq!(ms(1e20), ceiling, "1e20 seconds (finite, past i64::MAX milliseconds) clamps");
        assert_eq!(ms(0.0005), 0, "half a millisecond truncates to 0");
        assert_eq!(ms(2.5), 2_500);
        assert_eq!(ms(f64::from(i32::MAX) / 1000.0), ceiling, "the i32::MAX boundary is inclusive");
        for secs in [0.0019, 1.5, 5.0, 1e300] {
            assert_eq!(busy_timeout_of(secs).subsec_nanos() % 1_000_000, 0, "{secs}: whole milliseconds");
        }
    }

}
