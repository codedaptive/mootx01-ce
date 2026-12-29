//! `PgTimestampMicros`: a TIMESTAMPTZ cell's raw count, its range check and refusal text.

use super::*;

/// 2000-01-01T00:00:00Z, PostgreSQL's timestamp origin, in Unix epoch
/// milliseconds.
const POSTGRES_EPOCH_MS: i64 = 946_684_800_000;

/// A TIMESTAMPTZ cell as PostgreSQL stores it: the raw count of microseconds
/// since 2000-01-01T00:00:00Z (`i64::MAX` is its `infinity`, `i64::MIN` its
/// `-infinity`). `read_value` reads every `Timestamp` column through it
/// rather than through chrono's `DateTime<Utc>`, which refuses ±infinity and
/// anything past year 262142 with a driver message that cannot name the
/// value, and reads years 10000 to 262142 as instants no kit writer stores.
/// Reading the raw count lets one range check refuse all of them with the
/// value named (`timestamp_millis_in_range`). Accepts TIMESTAMPTZ only, the
/// one server type `DateTime<Utc>` accepts and the DDL emits for a
/// timestamp.
pub(super) struct PgTimestampMicros(pub(super) i64);

impl<'a> postgres::types::FromSql<'a> for PgTimestampMicros {
    fn from_sql(
        _ty: &postgres::types::Type,
        raw: &'a [u8],
    ) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        // The binary form is an 8-byte big-endian signed count.
        let bytes: [u8; 8] = raw.try_into().map_err(|_| format!("timestamp is {} bytes, not 8", raw.len()))?;
        Ok(Self(i64::from_be_bytes(bytes)))
    }

    fn accepts(ty: &postgres::types::Type) -> bool {
        *ty == postgres::types::Type::TIMESTAMPTZ
    }
}

/// The epoch millisecond of a stored TIMESTAMPTZ (`micros` since
/// 2000-01-01T00:00:00Z) floored to the millisecond, the floor
/// `parse_iso8601` applies to fraction digits, or `None` when it is outside
/// [`MIN_ROUND_TRIP_MS`, `MAX_ROUND_TRIP_MS`] (PERSISTENCEKIT_SPEC I-3). The
/// accepted range is exactly the write clamp's, so every value a read
/// returns writes back unchanged through every backend; a value outside it
/// was not written by a kit writer and is refused, never clamped.
/// `div_euclid` floors toward negative infinity, and
/// `i64::MIN / 1000` plus the origin stays inside i64, so ±infinity cannot
/// overflow.
pub(super) fn timestamp_millis_in_range(micros: i64) -> Option<i64> {
    let millis = micros.div_euclid(1000) + POSTGRES_EPOCH_MS;
    (MIN_ROUND_TRIP_MS..=MAX_ROUND_TRIP_MS).contains(&millis).then_some(millis)
}

/// The detail of an out-of-range refusal; with `read_value`'s prefix it is
/// the `stored_text` "postgres read failed: timestamp <V> is outside
/// 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z", where V is
/// `infinity`, `-infinity`, or "<n> microseconds since 2000-01-01T00:00:00Z"
/// with the raw stored count. Unlike the other
/// read failures it carries the value: the ruling names it, and an instant
/// outside 0001-9999 is a timestamp out of range, not row content.
pub(super) fn timestamp_out_of_range_text(micros: i64) -> String {
    let value = match micros {
        i64::MAX => "infinity".to_owned(),
        i64::MIN => "-infinity".to_owned(),
        _ => format!("{micros} microseconds since 2000-01-01T00:00:00Z"),
    };
    format!("timestamp {value} is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z")
}
