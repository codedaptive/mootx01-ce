//! Why a manager-lane action failed (S-527), and the code moot-mgr's control routes report
//! for it.

/// Why a lane action failed. No case carries the password, the setup code, key bytes or a
/// token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManagerLaneError {
    LaneNotRunning,
    Unreachable,
    PasswordTooShort,
    PasswordNotSet,
    PasswordWrong,
    SetupRefused,
    /// Retry-After in whole seconds; None when absent or an HTTP-date.
    Throttled { retry_after_seconds: Option<i64> },
    Busy { retry_after_seconds: Option<i64> },
    Unavailable,
    Refused { status: u16, code: Option<String> },
    BadResponse,
    WeakVerifier,
    DaemonNotVerified,
    CredentialStale,
}

impl ManagerLaneError {
    /// The code moot-mgr's control routes report.
    pub(crate) fn code(&self) -> &str {
        match self {
            Self::LaneNotRunning => "lane_not_running",
            Self::Unreachable => "lane_unreachable",
            Self::PasswordTooShort => "password_too_short",
            Self::PasswordNotSet => "password_not_set",
            Self::PasswordWrong => "unauthorized",
            Self::SetupRefused => "setup_refused",
            Self::Throttled { .. } => "throttled",
            Self::Busy { .. } => "busy",
            Self::Unavailable => "unavailable",
            Self::Refused { code, .. } => code.as_deref().unwrap_or("refused"),
            Self::BadResponse => "bad_response",
            Self::WeakVerifier => "weak_verifier",
            Self::DaemonNotVerified => "daemon_not_verified",
            Self::CredentialStale => "credential_stale",
        }
    }

    /// A wrong password, no stored verifier, or a verifier the held keys were not derived
    /// for drops the whole credential. Every other failure keeps the keys, so a later
    /// status in the same run reuses them.
    pub(crate) fn drops_credential(&self) -> bool {
        matches!(self, Self::PasswordWrong | Self::PasswordNotSet | Self::CredentialStale)
    }
}
