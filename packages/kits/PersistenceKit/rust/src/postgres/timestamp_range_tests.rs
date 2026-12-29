// codechi:test zit
//! The TIMESTAMPTZ read's range check and refusal text (PERSISTENCEKIT_SPEC I-3), without a server.

use super::{
    timestamp_millis_in_range, timestamp_out_of_range_text, PgTimestampMicros, MAX_ROUND_TRIP_MS,
    MIN_ROUND_TRIP_MS,
};
use postgres::types::{FromSql, Type};

/// 0001-01-01T00:00:00Z and the last microsecond of 9999, in microseconds
/// since 2000-01-01T00:00:00Z.
const FLOOR_MICROS: i64 = -63_082_281_600_000_000;
const CEILING_MICROS: i64 = 252_455_615_999_999_999;

/// The accepted range is exactly the write clamp's, floored to the
/// millisecond; the microsecond on either side of it and ±infinity are
/// refused.
#[test]
fn timestamp_range_check_accepts_exactly_the_write_clamp_range() {
    assert_eq!(timestamp_millis_in_range(FLOOR_MICROS), Some(MIN_ROUND_TRIP_MS));
    assert_eq!(timestamp_millis_in_range(CEILING_MICROS), Some(MAX_ROUND_TRIP_MS));
    assert_eq!(timestamp_millis_in_range(-1), Some(946_684_799_999), "floors before 2000");
    assert_eq!(timestamp_millis_in_range(-1_001), Some(946_684_799_998), "floors before 2000");
    for micros in [FLOOR_MICROS - 1, CEILING_MICROS + 1, i64::MAX, i64::MIN] {
        assert_eq!(timestamp_millis_in_range(micros), None, "{micros} is refused");
    }
}

/// The refusal names the stored value, with ±infinity as the server names it.
#[test]
fn timestamp_out_of_range_text_names_the_stored_value() {
    let suffix = " is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z";
    assert_eq!(timestamp_out_of_range_text(i64::MAX), format!("timestamp infinity{suffix}"));
    assert_eq!(timestamp_out_of_range_text(i64::MIN), format!("timestamp -infinity{suffix}"));
    assert_eq!(
        timestamp_out_of_range_text(CEILING_MICROS + 1),
        format!("timestamp 252455616000000000 microseconds since 2000-01-01T00:00:00Z{suffix}")
    );
}

/// The cell decodes the 8-byte big-endian count from TIMESTAMPTZ only;
/// any other length is an error, which `read_value` raises.
#[test]
fn timestamp_cell_decodes_the_raw_count() {
    let decoded = PgTimestampMicros::from_sql(&Type::TIMESTAMPTZ, &i64::MAX.to_be_bytes()).unwrap();
    assert_eq!(decoded.0, i64::MAX);
    assert_eq!(PgTimestampMicros::from_sql(&Type::TIMESTAMPTZ, &(-1i64).to_be_bytes()).unwrap().0, -1);
    assert!(PgTimestampMicros::from_sql(&Type::TIMESTAMPTZ, &[0u8; 4]).is_err());
    assert!(PgTimestampMicros::accepts(&Type::TIMESTAMPTZ));
    assert!(!PgTimestampMicros::accepts(&Type::TIMESTAMP) && !PgTimestampMicros::accepts(&Type::INT8));
}
