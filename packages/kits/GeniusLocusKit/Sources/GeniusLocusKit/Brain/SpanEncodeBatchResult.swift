import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

// MARK: - SpanEncodeBatchResult

/// Outcome of one `SpanEncodeDuty.encodeBatch` invocation.
public struct SpanEncodeBatchResult: Sendable, Equatable {
    public let encoded: Int
    public let skipped: Int
    public let failed: Int

    public let encodedSourceIDs: [String]
    public let firstFailure: SpanEncodeFailureKind?
    public let gaveWay: Bool

    public init(encoded: Int, skipped: Int, failed: Int, encodedSourceIDs: [String] = [],
                firstFailure: SpanEncodeFailureKind? = nil, gaveWay: Bool = false) {
        self.encodedSourceIDs = encodedSourceIDs
        self.encoded = encoded; self.skipped = skipped; self.failed = failed
        self.firstFailure = firstFailure
        self.gaveWay = gaveWay
    }
}
