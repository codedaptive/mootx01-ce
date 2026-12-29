//! `ManagerLaneRefusal`: why the manager lane gate refused a request.
//!
//! No test file of its own: an enum with no behaviour; every gate test
//! compares against its cases.

/// The errors the gate returns and the lane's router answers as HTTP errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerLaneRefusal {
    /// `clientFirst` or `clientFinal` out of form: wrong GS2 header, a
    /// non-empty username, a short or undecodable nonce, a nonce that does
    /// not extend the exchange's, `c=` other than `biws`, or a proof that is
    /// not 32 bytes.
    ExchangeMalformed,
    /// No verifier stored, on `start_exchange`.
    PasswordNotSet,
    /// Unknown, used or lapsed exchange, or a start that a completed set overtook.
    ExchangeInvalid,
    /// The client proof does not match the stored verifier.
    ProofWrong,
    /// No token presented (none or empty).
    TokenMissing,
    /// Unknown, expired or revoked token.
    TokenInvalid,
    /// No open window: never opened, expired, used, or closed by wrong codes.
    NoSetupWindow,
    /// No code or a wrong code presented to an open window.
    SetupCodeWrong,
    /// A setup's iteration count is not the gate's, its salt is not 16
    /// bytes, or a key is not 32 bytes.
    VerifierMalformed,
    /// Locked out; the ceiling of the seconds left, at least 1.
    Throttled { retry_after_seconds: u64 },
    /// A short random draw, or the verifier store or the challenge file failed.
    Unavailable,
}
