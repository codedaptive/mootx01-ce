// EstateLifecycleRequest.swift
//
// Codable wire shape for the moot-mgr ADMIN PLANE, reached only through the gated
// control surface (HTTPReadAPI.applyControl). Metadata only; no rung/memory content.

import Foundation
import GeniusLocusKit

// MARK: - EstateLifecycleRequest (quiesce / drain)

/// The body of a lifecycle verb (`/api/control/estate/quiesce|drain`): the
/// estate UUID the action targets. Decoding ignores any other key in the body,
/// so a body that also carries `confirmName` decodes to the same request.
public struct EstateLifecycleRequest: Codable, Sendable, Equatable {
    /// Target estate UUID (string form of `EstateHandle.estateUUID`).
    public let estateUUID: String

    /// Build a lifecycle request for the estate with the given UUID.
    public init(estateUUID: String) {
        self.estateUUID = estateUUID
    }
}
