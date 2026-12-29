//! `rfc3339_millis`: epoch milliseconds of a caller instant.

use super::decode_helpers::parse_rfc3339;

/// Epoch milliseconds of an ISO-8601 extended-format instant with a zone, or
/// `None`: `YYYY-MM-DDTHH:MM:SS`, every field fixed-width ASCII digits, then
/// `Z` or an offset `+hh:mm`, `+hhmm` or `+hh` (applied); with `fraction`, any
/// number of fractional-second digits (the first three kept). This accept set
/// is the contract (ARIA_MCP_INTERFACE §16.1); anything outside
/// it is refused, for example single-digit fields, other year widths, `z`,
/// `GMT`, text after the zone, hour 24, out-of-range offsets, and a day the
/// month does not have. The shared fixture
/// `Tests/Conformance/aria_v2_instant_accept_set.json` pins both ports.
/// Every caller instant uses it: `moot_file_memory`'s `event_time` (decode
/// check and filed instant), the event-window bounds, the lens instants and
/// dream `now`; journal and fact dates call it without fractions.
pub(crate) fn rfc3339_millis(value:&str,fraction:bool)->Option<i64>{ parse_rfc3339(value,"value",fraction).ok() }
