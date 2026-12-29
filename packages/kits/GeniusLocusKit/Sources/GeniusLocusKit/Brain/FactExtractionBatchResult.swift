import CryptoKit
import FactExtractionKit
import Foundation
import LocusKit
import SubstrateKernel

/// Outcome of one bounded source-grounded fact duty invocation.
public struct FactExtractionBatchResult: Sendable, Equatable {
    public let completedSources: Int
    public let factsFiled: Int
    public let candidatesRejected: Int
    public let skippedSources: Int
    public let failedSources: Int
    public var chunksProcessed: Int = 0
    public var scannedSources: Int = 0
    public var deferredSources: Int = 0
    public var inapplicableSources: Int = 0
    public var rejectedSources: Int = 0
    /// Sources whose publication was refused because their access policy or
    /// provenance changed while the model ran
    /// (`FactPublicationRefusal.reason`). Each keeps its extraction debt and
    /// is re-inferred on a later pass.
    public var refusedSources: Int = 0
    public var madeProgress: Bool = false

    public init(
        completedSources: Int, factsFiled: Int, candidatesRejected: Int,
        skippedSources: Int, failedSources: Int
    ) {
        self.completedSources = completedSources
        self.factsFiled = factsFiled
        self.candidatesRejected = candidatesRejected
        self.skippedSources = skippedSources
        self.failedSources = failedSources
    }
}
