//! Inherent impl of `TypedConflictValue`: canonical bytes and equivalence.

use super::TypedConflictValue;

impl TypedConflictValue {
    /// The canonical identity bytes (SUBSTRATEML_SPEC §5.27, Canonical serialization).
    pub fn canonical_bytes(&self) -> String {
        match self {
            Self::Boolean(b) => format!("b:{}", if *b { "true" } else { "false" }),
            Self::Integer(i) => format!("i:{i}"),
            Self::Decimal { mantissa, scale } => {
                let mut m = *mantissa;
                let mut s = *scale as i64;
                while s > 0 && m % 10 == 0 {
                    m /= 10;
                    s -= 1;
                }
                if s == 0 {
                    return format!("d:{m}");
                }
                let negative = m < 0;
                let digits = m.unsigned_abs().to_string();
                let width = (s + 1).max(digits.len() as i64) as usize;
                let padded = format!("{digits:0>width$}");
                let cut = padded.len() - s as usize;
                format!(
                    "d:{}{}.{}",
                    if negative { "-" } else { "" },
                    &padded[..cut],
                    &padded[cut..]
                )
            }
            Self::Duration { seconds } => format!("dur:{seconds}"),
            Self::Date { year, month, day } => format!("dt:{year:04}-{month:02}-{day:02}"),
            Self::Instant(t) => format!("ts:{t}"),
            Self::Version(comps) => format!(
                "v:{}",
                comps.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(".")
            ),
            Self::EnumToken { rule_id, token } => format!("e:{rule_id}#{token}"),
            Self::EntityId(id) => format!("id:{id}"),
            Self::NormalizedString(s) => format!("s:{s}"),
        }
    }

    /// Exact equivalence — canonical-byte equality.
    pub fn is_equivalent(&self, other: &Self) -> bool {
        self.canonical_bytes() == other.canonical_bytes()
    }
}
