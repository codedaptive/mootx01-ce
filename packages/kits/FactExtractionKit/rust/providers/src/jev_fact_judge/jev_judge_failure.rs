/// Why a Jev request did not produce a verdict. No case carries the key or the
/// request; `Display` is a fixed text. Swift twin: `JevJudgeFailure`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JevJudgeFailure {
    /// No network path to the service.
    Offline,
    /// A read or write took longer than the timeout.
    Timeout,
    /// HTTP 429.
    RateLimited,
    /// A 3xx answer: redirects are refused.
    Redirect,
    /// The body passed the size cap (`JEV_MAXIMUM_RESPONSE_BYTES`).
    Oversized,
    /// The answer is not an HTTP/1.x response with a whole body (a chunked
    /// body included) holding `answers.stated.noul` in [0, 1].
    Malformed,
    /// Any other HTTP status.
    Status(u16),
    /// Any other transport failure; its fixed label.
    Transport(String),
}

impl std::fmt::Display for JevJudgeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Offline => f.write_str("jev judge: offline"),
            Self::Timeout => f.write_str("jev judge: timed out"),
            Self::RateLimited => f.write_str("jev judge: rate limited"),
            Self::Redirect => f.write_str("jev judge: redirect refused"),
            Self::Oversized => f.write_str("jev judge: response over the size cap"),
            Self::Malformed => f.write_str("jev judge: malformed answer"),
            Self::Status(code) => write!(f, "jev judge: HTTP {code}"),
            Self::Transport(label) => write!(f, "jev judge: transport failure ({label})"),
        }
    }
}

impl std::error::Error for JevJudgeFailure {}

impl JevJudgeFailure {
    /// Whether the failure names the service or the path to it, which pauses
    /// Jev (`JEV_PAUSE_MILLIS`).
    pub fn pauses_jev(&self) -> bool {
        matches!(self, Self::Offline | Self::Timeout | Self::RateLimited | Self::Transport(_))
    }

    /// Whether the service refused the key (HTTP 401 or 403): no text is sent
    /// with that key again until the estate holds another.
    pub fn rejects_key(&self) -> bool { matches!(self, Self::Status(401) | Self::Status(403)) }
}
