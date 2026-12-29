// AriaV2LensLowerAuthority.swift — the typed lens lower authority protocol.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

/// The shared request/result boundary used by the recall/lens family.  Hosts
/// may substitute this protocol in focused tests without fabricating a legacy
/// tool response.
public protocol AriaV2LensLowerAuthority: Sendable {
    func execute(
        _ request: AriaV2RecallLensRequest,
        context: AriaV2LensLower.Context
    ) async throws -> AriaV2RecallLensOutcome
}
