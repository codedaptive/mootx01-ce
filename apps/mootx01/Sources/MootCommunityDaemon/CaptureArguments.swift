// CaptureArguments.swift
// Arguments of moot_community_capture (CORE-04).

import Foundation

/// Arguments for `moot_community_capture`.
///
/// Parsed fail-closed from the JSONValue arguments object — unknown fields throw
/// `invalidParams`. All fields required; boolean fields must be JSON booleans
/// (not numbers or strings). `sensitivity` must be one of the four known values.
public struct CaptureArguments: Sendable {
    public let requestID: UUID
    public let subject: String
    public let content: String
    public let destinationID: String
    public let sensitivity: CaptureSensitivity
    public let exportEligible: Bool
    public let lanEligible: Bool

    public init(
        requestID: UUID,
        subject: String,
        content: String,
        destinationID: String,
        sensitivity: CaptureSensitivity,
        exportEligible: Bool,
        lanEligible: Bool
    ) {
        self.requestID = requestID
        self.subject = subject
        self.content = content
        self.destinationID = destinationID
        self.sensitivity = sensitivity
        self.exportEligible = exportEligible
        self.lanEligible = lanEligible
    }
}
