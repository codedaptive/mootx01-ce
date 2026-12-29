use super::{template_normalized, FactTemplatePayload};
use crate::CanonicalTemporalPrecision;

/// Validate observed birthday precision while retaining the original date
/// string. The date is the birthday factoid's `value` slot. Swift: `validVariant`.
pub fn valid_template_variant(payload: &FactTemplatePayload) -> bool {
    if payload.template != "birthday" {
        return true;
    }
    let raw = template_normalized(
        payload
            .fields
            .get("value")
            .map(String::as_str)
            .unwrap_or(""),
    );
    match payload.variant.as_deref() {
        // A birthday without a variant (a selector that names templates only,
        // over a library with variants removed) is valid when its date has the
        // precision of any birthday variant. Swift: `validVariant`.
        None => BIRTHDAY_VARIANTS.iter().any(|variant| birthday_precision_holds(&raw, variant)),
        Some(variant) => birthday_precision_holds(&raw, variant),
    }
}

/// The birthday variants, each an observed precision.
const BIRTHDAY_VARIANTS: [&str; 4] = ["full_date", "month_day", "month_only", "relative"];

/// Whether the normalized `raw` date has the precision `variant` names.
fn birthday_precision_holds(raw: &str, variant: &str) -> bool {
    let precision = crate::canonical_fact::explicit_date_precision(raw);
    match variant {
        "full_date" => precision == Some(CanonicalTemporalPrecision::Day),
        "month_day" => precision == Some(CanonicalTemporalPrecision::MonthDay),
        "month_only" => {
            raw.split_whitespace().count() == 1
                && precision.is_none()
                && crate::canonical_fact::explicit_date_precision(&format!("{raw} 1"))
                    == Some(CanonicalTemporalPrecision::MonthDay)
        }
        "relative" => {
            let words: Vec<_> = raw.split_whitespace().collect();
            let days = [
                "monday",
                "tuesday",
                "wednesday",
                "thursday",
                "friday",
                "saturday",
                "sunday",
            ];
            let units = [
                "day", "days", "week", "weeks", "month", "months", "year", "years",
            ];
            let count = |value: &str| {
                [
                    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
                    "eleven", "twelve",
                ]
                .contains(&value)
                    || value.parse::<u32>().is_ok_and(|n| n > 0)
            };
            match words.as_slice() {
                [one] => ["today", "tomorrow", "yesterday"].contains(one) || days.contains(one),
                [first, last] => {
                    ["next", "last", "this", "coming", "following", "previous"].contains(first)
                        && (units.contains(last) || days.contains(last))
                }
                [first, second, third] => {
                    (*first == "in" && count(second) && units.contains(third))
                        || (count(first) && units.contains(second) && *third == "ago")
                }
                _ => false,
            }
        }
        _ => false,
    }
}
