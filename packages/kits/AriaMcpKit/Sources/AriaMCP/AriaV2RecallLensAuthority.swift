// AriaV2RecallLensAuthority.swift — the typed lower-kit recall authority protocol.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Direct lower-kit adapters return already-typed data.  They must never call
/// selected-v2 entry points or parse a legacy renderer response.
public protocol AriaV2RecallLensAuthority: Sendable {
    func execute(_ request: AriaV2RecallLensRequest) async throws -> AriaV2RecallLensOutcome
}
