//! `ZoneOffsetRule`: a timezone's UTC offset as a function of the instant.

/// A timezone rule: seconds EAST of UTC (the `tm_gmtoff` convention) in effect
/// at a given epoch-SECOND instant.
///
/// Resolving a local midnight needs exactly this much of a calendar system,
/// and it must be asked as a *function of the instant* rather than sampled
/// once: across a DST transition the offset at grant time and the offset at
/// the boundary being computed are different numbers, and it is the
/// boundary's offset that defines the instant.
///
/// `host_utc_offset_seconds_at` is the real rule. Tests pass fixed or
/// synthetic rules in its place.
pub type ZoneOffsetRule = fn(i64) -> i64;
