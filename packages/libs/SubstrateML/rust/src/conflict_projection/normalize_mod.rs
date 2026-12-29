//! The public `normalize` module, verbatim; the root re-exports it.
use super::TypedConflictValue;

/// Deterministic normalization helpers (SUBSTRATEML_SPEC §5.27, Canonical
/// serialization). Identity fields here are ASCII
/// by construction (registry tokens and generated corpora). NFC is not
/// implemented and no rule requires it. Whitespace collapse and lowercasing are
/// identical over ASCII, and the golden corpus pins the behavior.
pub mod normalize {
    use super::TypedConflictValue;

    pub fn collapse(raw: &str) -> String {
        raw.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn enum_token(raw: &str) -> String {
        collapse(raw).to_lowercase()
    }

    pub fn dimension_key(raw: &str) -> String {
        collapse(raw).to_lowercase()
    }

    fn closed_enum(rule_id: &'static str, members: &[&str], raw: &str) -> Option<TypedConflictValue> {
        let token = enum_token(raw);
        if members.iter().any(|m| enum_token(m) == token) {
            Some(TypedConflictValue::EnumToken {
                rule_id: rule_id.to_string(),
                token,
            })
        } else {
            None
        }
    }

    pub fn employer(raw: &str) -> Option<TypedConflictValue> {
        closed_enum(
            "dim.person.employer",
            &["Acme Robotics", "Northwind Analytics", "Beta Corp", "Vireo Systems", "Halcyon Labs"],
            raw,
        )
    }

    pub fn city(raw: &str) -> Option<TypedConflictValue> {
        closed_enum(
            "dim.person.city",
            &["Lisbon", "Toronto", "Osaka", "Nairobi", "Reykjavik"],
            raw,
        )
    }

    pub fn role(raw: &str) -> Option<TypedConflictValue> {
        closed_enum(
            "dim.person.role",
            &["staff engineer", "engineering manager", "principal architect",
              "director of platform", "technical lead"],
            raw,
        )
    }

    pub fn primary_language(raw: &str) -> Option<TypedConflictValue> {
        closed_enum(
            "dim.person.primary_language",
            &["Swift", "Rust", "Elixir", "OCaml", "Zig"],
            raw,
        )
    }

    /// Strict ISO `YYYY-MM-DD` only.
    pub fn launch_date(raw: &str) -> Option<TypedConflictValue> {
        let s = collapse(raw);
        let parts: Vec<&str> = s.split('-').collect();
        if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
            return None;
        }
        let y: i32 = parts[0].parse().ok()?;
        let m: u8 = parts[1].parse().ok()?;
        let d: u8 = parts[2].parse().ok()?;
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return None;
        }
        Some(TypedConflictValue::Date { year: y, month: m, day: d })
    }

    /// USD decimal with exact `k`/`m` suffix scaling.
    pub fn budget_ceiling(raw: &str) -> Option<TypedConflictValue> {
        let mut s = collapse(raw).to_lowercase();
        s = s.replace("usd", "").replace(['$', ','], "");
        let mut s = s.trim().to_string();
        let mut multiplier: i64 = 1;
        if let Some(stripped) = s.strip_suffix('k') {
            multiplier = 1_000;
            s = stripped.trim().to_string();
        } else if let Some(stripped) = s.strip_suffix('m') {
            multiplier = 1_000_000;
            s = stripped.trim().to_string();
        }
        if s.is_empty() {
            return None;
        }
        let negative = s.starts_with('-');
        if negative {
            s = s[1..].to_string();
        }
        let pieces: Vec<&str> = s.split('.').collect();
        if pieces.len() > 2 || pieces.iter().any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit())) {
            return None;
        }
        let int_part: i64 = pieces[0].parse().ok()?;
        let mut mantissa = int_part;
        let mut scale: u8 = 0;
        if pieces.len() == 2 {
            let frac = pieces[1];
            if frac.len() > 6 {
                return None;
            }
            let frac_val: i64 = frac.parse().ok()?;
            scale = frac.len() as u8;
            for _ in 0..scale {
                mantissa = mantissa.checked_mul(10)?;
            }
            mantissa = mantissa.checked_add(frac_val)?;
        }
        mantissa = mantissa.checked_mul(multiplier)?;
        if negative {
            // Unchecked negation is safe here: `mantissa` is built only from
            // digit-string parses (sign already stripped) and the checked ops
            // above, so it is in `0..=i64::MAX` and can never be `i64::MIN`,
            // the one value whose negation overflows.
            mantissa = -mantissa;
        }
        Some(TypedConflictValue::Decimal { mantissa, scale })
    }

    /// Exact duration: `<n>h`/`<n>min`/`<n>s` → seconds.
    ///
    /// Fails closed on overflow, matching `budget_ceiling`: the unit multiply
    /// is checked, so a value that does not fit in `i64` seconds returns
    /// `None` exactly as an unparseable one does. This is an overflow guard,
    /// not a range policy — `i64::MAX` seconds is still accepted through the
    /// `s` suffix, where the multiplier is 1 and nothing overflows.
    pub fn duration(raw: &str) -> Option<TypedConflictValue> {
        let s = collapse(raw).to_lowercase().replace(' ', "");
        let value = |suffix: &str, mult: i64| -> Option<TypedConflictValue> {
            let n: i64 = s.strip_suffix(suffix)?.parse().ok()?;
            Some(TypedConflictValue::Duration { seconds: n.checked_mul(mult)? })
        };
        value("min", 60).or_else(|| value("h", 3600)).or_else(|| value("s", 1))
    }
}
