// Caller-supplied bounds on complete-form reference expansion.

import Foundation
import MootProductIdentity

/// Caller-supplied bounds on repeated-text expansion, measured in UTF-8 bytes.
public struct ReferenceExpansionLimits: Sendable, Equatable {
    /// Maximum UTF-8 byte count of the reconstructed text.
    public let maxBytes: Int
    /// Maximum reconstructed byte count as a multiple of the representation's bytes.
    public let maxRatio: Int

    /// Creates expansion limits from explicit byte and ratio bounds.
    public init(maxBytes: Int, maxRatio: Int) {
        self.maxBytes = maxBytes
        self.maxRatio = maxRatio
    }

    /// Copies expansion bounds from settings already supplied by the caller, without I/O.
    public init(settings: MootProductIdentity.Settings) {
        self.init(maxBytes: settings.contextDistillReferenceExpansionMaxBytes,
                  maxRatio: settings.contextDistillReferenceExpansionMaxRatio)
    }
}
