// grant_lifetime.rs — GrantLifetime, how long a grant lives, its signing token and expiry.

use super::signing_format::{format_f64_payload, reference_date_seconds};

/// How long a grant lives, per §7.
#[derive(Debug, Clone, PartialEq)]
pub enum GrantLifetime {
    Permanent,
    Until(f64),       // Unix epoch seconds (1970-01-01)
    DecayWindow { seconds: i64 },
}

impl GrantLifetime {
    /// Deterministic token for the signing payload. Covered by the signature; the format is fixed.
    pub fn signing_token(&self) -> String {
        match self {
            GrantLifetime::Permanent => "permanent".to_string(),
            GrantLifetime::Until(t) => format!("until:{}", format_f64_payload(reference_date_seconds(*t))),
            GrantLifetime::DecayWindow { seconds } => format!("decay:{seconds}"),
        }
    }

    /// The expiry instant in Unix epoch seconds, or `None` if permanent.
    pub fn expiry(&self, issued_at: f64) -> Option<f64> {
        match self {
            GrantLifetime::Permanent => None,
            GrantLifetime::Until(t) => Some(*t),
            GrantLifetime::DecayWindow { seconds } => Some(issued_at + *seconds as f64),
        }
    }
}
