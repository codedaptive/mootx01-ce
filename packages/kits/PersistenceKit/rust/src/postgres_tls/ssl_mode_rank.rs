//! `SslModeRank`: libpq `sslmode` values ranked weakest to strongest.

use super::PostgresTlsMode;

/// Security ranking for libpq `sslmode` values, ordered from weakest to
/// strongest. Used by `effective_sslmode` to enforce the no-downgrade rule.
///
/// The ordering matches libpq's own security progression (PostgreSQL docs,
/// "SSL Support" table). `PartialOrd`/`Ord` derive gives the natural
/// enum-ordinal ordering (Disable=0 < Allow=1 < ... < VerifyFull=5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SslModeRank {
    /// `sslmode=disable` — plaintext only; TLS refused even if the server
    /// offers it.
    Disable,
    /// `sslmode=allow` — prefer plaintext; use TLS only if the server
    /// requires it. Stronger than Disable (allows TLS as a fallback) but
    /// weaker than Prefer (does not attempt TLS proactively).
    Allow,
    /// `sslmode=prefer` — attempt TLS; fall back to plaintext if the server
    /// does not support it. The libpq default.
    Prefer,
    /// `sslmode=require` — TLS mandatory; plaintext refused. Does not verify
    /// the server certificate.
    Require,
    /// `sslmode=verify-ca` — TLS mandatory + server certificate must be
    /// signed by a trusted CA. Does not verify the hostname.
    VerifyCa,
    /// `sslmode=verify-full` — TLS mandatory + certificate CA check +
    /// hostname verification. Highest libpq security level.
    VerifyFull,
}

impl SslModeRank {
    /// Parse a libpq `sslmode` string to its rank. Returns `None` for
    /// unrecognised values so callers can apply conservative handling
    /// (preserve the unknown value verbatim rather than overwriting it).
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "disable" => Some(Self::Disable),
            "allow" => Some(Self::Allow),
            "prefer" => Some(Self::Prefer),
            "require" => Some(Self::Require),
            "verify-ca" => Some(Self::VerifyCa),
            "verify-full" => Some(Self::VerifyFull),
            _ => None,
        }
    }

    /// Return the libpq string representation of this rank.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disable => "disable",
            Self::Allow => "allow",
            Self::Prefer => "prefer",
            Self::Require => "require",
            Self::VerifyCa => "verify-ca",
            Self::VerifyFull => "verify-full",
        }
    }

    /// Convert a `PostgresTlsMode` env-var setting to its `SslModeRank`.
    ///
    /// The env var expresses only three levels. `Disable` → weakest,
    /// `Prefer` → middle, `Require` → strong (but below verify-ca/verify-full).
    pub fn from_tls_mode(mode: PostgresTlsMode) -> Self {
        match mode {
            PostgresTlsMode::Disable => Self::Disable,
            PostgresTlsMode::Prefer => Self::Prefer,
            PostgresTlsMode::Require => Self::Require,
        }
    }

    /// True when this rank requires a TLS connector (`MakeTlsConnector`).
    ///
    /// Only `Disable` uses `NoTls`; every other level — including `Allow`
    /// (the server may upgrade) — is served by a TLS-capable connector.
    /// The `sslmode=` value in the connection string tells the postgres crate
    /// the exact policy; the connector just needs to be TLS-capable.
    pub fn uses_tls(self) -> bool {
        self != Self::Disable
    }
}
