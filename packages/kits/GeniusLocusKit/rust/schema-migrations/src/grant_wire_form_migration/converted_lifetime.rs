// The new-form `lifetime_json` for a stored lifetime text.

use genius_locus_kit::GrantLifetime;
use persistence_kit::timestamp::clamp_round_trip_ms;
use serde_json::Value;

use super::legacy_swift_case::legacy_swift_case;

/// Seconds from 1970-01-01 UTC to 2001-01-01 UTC, the epoch of Swift's
/// synthesized `Date` encoding.
const REFERENCE_DATE_UNIX_SECS: f64 = 978_307_200.0;

/// The new-form `lifetime_json` for `text`: `text` itself when it already is
/// the new form, the conversion of a legacy Swift or Rust form, or `None`.
pub fn converted_lifetime(text: &str) -> Option<String> {
    if serde_json::from_str::<GrantLifetime>(text).is_ok() {
        return Some(text.to_string());
    }
    let value: Value = serde_json::from_str(text).ok()?;
    if value.get("type").and_then(Value::as_str) == Some("until") {
        // This port's pre-1.17 form: Unix seconds, taken to the millisecond
        // the store keeps, as the issue path takes every instant.
        let unix = value.get("deadline").and_then(Value::as_f64)?;
        let lifetime = GrantLifetime::Until(genius_locus_kit::Grant::stored_instant(unix));
        return serde_json::to_string(&lifetime).ok();
    }
    let (case, payload) = legacy_swift_case(text)?;
    let lifetime = match case.as_str() {
        "permanent" => GrantLifetime::Permanent,
        "until" => {
            // Seconds since 2001-01-01, taken to the millisecond by Swift's
            // codec rule (`ISO8601.epochMilliseconds`):
            // floor((reference + 978307200) * 1000 + 0.5), then the store's clamp.
            let reference = payload.get("_0").and_then(Value::as_f64)?;
            let millis = ((reference + REFERENCE_DATE_UNIX_SECS) * 1000.0 + 0.5).floor();
            if !millis.is_finite() || millis.abs() >= 9.0e15 {
                return None;
            }
            GrantLifetime::Until(clamp_round_trip_ms(millis as i64) as f64 / 1000.0)
        }
        "decayWindow" => GrantLifetime::DecayWindow { seconds: payload.get("seconds").and_then(Value::as_i64)? },
        _ => return None,
    };
    serde_json::to_string(&lifetime).ok()
}
