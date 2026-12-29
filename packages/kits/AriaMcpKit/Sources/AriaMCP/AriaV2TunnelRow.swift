// One tunnel edge on a depth:full memory record.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

/// A single tunnel edge attached to a depth:full memory record.
///
/// Carries the minimum fields for a caller to understand who a memory is
/// connected to and follow the connection: the tunnel's own id, relationship
/// kind and current lifecycle, and the far-end drawer id when the far end is
/// a specific drawer rather than a room-level endpoint.
///
/// Sensitivity disclosure follows the connection-tools rule: the tunnel itself
/// must be at or below the request's sensitivity ceiling, and the far-endpoint
/// drawer (when present) must also be at or below that ceiling.
public struct AriaV2TunnelRow: Sendable, Equatable {
    public let tunnelID: UUID
    public let kind: String
    public let lifecycle: String
    public let farEndpointID: UUID?

    public init(tunnelID: UUID, kind: String, lifecycle: String, farEndpointID: UUID?) {
        self.tunnelID = tunnelID
        self.kind = kind
        self.lifecycle = lifecycle
        self.farEndpointID = farEndpointID
    }
}
