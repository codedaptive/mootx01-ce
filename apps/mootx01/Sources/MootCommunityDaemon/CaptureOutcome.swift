// CaptureOutcome.swift
// Result of moot_community_capture (CORE-04); wire discriminator "outcome".

import Foundation

/// Result of `moot_community_capture`. Discriminated by the "outcome" field.
///
/// applied:  capture succeeded; carries recordID and effectivePolicy.
/// refused:  validation rejected the request; carries field + reason code.
/// failed:   unexpected internal failure; carries reason code.
public enum CaptureOutcome: Sendable {
    case applied(recordID: UUID, effectivePolicy: CapturePolicy)
    case refused(field: CaptureRefusedField, reason: String)
    case failed(reason: String)
}
