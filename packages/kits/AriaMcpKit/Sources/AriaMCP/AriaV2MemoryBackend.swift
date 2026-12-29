// The typed estate seam of the v2 memory operations.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

/// A typed estate seam. It only exchanges request and record values; no JSON
/// runner, text renderer, or legacy dispatch result crosses it.
public protocol AriaV2MemoryBackend: Sendable {
    func file(_ request: AriaV2FileMemoryRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2MemoryRecord
    func search(_ request: AriaV2MemorySearchRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2SearchResult
    func get(_ request: AriaV2MemoryGetRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2MemoryRecord]
}
