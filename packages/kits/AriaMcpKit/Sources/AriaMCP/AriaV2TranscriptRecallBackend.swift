// AriaV2TranscriptRecallBackend.swift — the typed seam around the strict transcript recipe.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit

/// Typed-only seam around the CognitionKit recipe. It deliberately exchanges
/// its output rather than a rendered tool response, so the v2 adapter cannot
/// accidentally accept a legacy generic-recall fallback.
public protocol AriaV2TranscriptRecallBackend: Sendable {
    func recall(
        _ request: AriaV2TranscriptRecallRequest,
        context: AriaV2MemoryOperationContext
    ) async throws -> TranscriptRecall.Output
}
