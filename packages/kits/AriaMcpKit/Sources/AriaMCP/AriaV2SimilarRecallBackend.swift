// AriaV2SimilarRecallBackend.swift — the typed seam around the similar-recall recipe.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit

/// Typed-only seam around the CognitionKit recipe. It exchanges the recipe's
/// output rather than a rendered tool response, so the v2 boundary cannot
/// accept a generic-recall fallback in place of the similarity lane.
public protocol AriaV2SimilarRecallBackend: Sendable {
    func recall(
        _ request: AriaV2SimilarRecallRequest,
        context: AriaV2MemoryOperationContext
    ) async throws -> SimilarRecall.Output
}
