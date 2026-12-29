// CaptureRefusedField.swift
// The field a capture refusal names (CORE-04).

/// The field that caused a capture refusal.
///
/// Wire values are the contract enum values — not Swift enum names.
/// Any unrecognised field in a response received by a client fails closed.
public enum CaptureRefusedField: String, Sendable, Codable {
    case destination    = "destination"
    case sensitivity    = "sensitivity"
    case exportEligibility = "export-eligibility"
    case lanEligibility    = "lan-eligibility"
    case content        = "content"
    case daemon         = "daemon"
}
