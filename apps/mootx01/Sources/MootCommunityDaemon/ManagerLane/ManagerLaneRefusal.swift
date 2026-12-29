// ManagerLaneRefusal.swift
//
// Why the manager lane gate refused a request: the errors ManagerLaneGate throws and
// ManagerLaneRouter answers as HTTP errors.

/// Why the gate refused a request.
public enum ManagerLaneRefusal: Error, Equatable, Sendable {
    /// `clientFirst` or `clientFinal` out of form: wrong GS2 header, a non-empty
    /// username, a short or undecodable nonce, a nonce that does not extend the
    /// exchange's, `c=` other than `biws`, or a proof that is not 32 bytes.
    case exchangeMalformed
    /// No verifier stored, on `startExchange`.
    case passwordNotSet
    /// Unknown, used or lapsed exchange, or a start that a completed set overtook.
    case exchangeInvalid
    /// The client proof does not match the stored verifier.
    case proofWrong
    /// No token presented (nil or empty).
    case tokenMissing
    /// Unknown, expired or revoked token.
    case tokenInvalid
    /// No open window: never opened, expired, used, or closed by wrong codes.
    case noSetupWindow
    case setupCodeWrong
    /// A setup's iteration count is not the gate's, its salt is not 16 bytes, or a key
    /// is not 32 bytes.
    case verifierMalformed
    /// Locked out; the ceiling of the seconds left, at least 1.
    case throttled(retryAfterSeconds: Int)
    /// Randomness or the SCRAM primitives are unavailable.
    case unavailable
}
