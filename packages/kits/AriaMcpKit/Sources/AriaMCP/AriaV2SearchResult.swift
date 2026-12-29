// The typed result of a backend memory search.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

/// The result of a backend memory search: typed records alongside the optional
/// packager answer block and the post-anchor-exclusion hit count for the
/// "found N candidate memory(ies)" compact text header.
///
/// `FakeMemoryBackend` in tests returns `answerBlock: nil` and uses
/// `records.count` as `totalCount`.
public struct AriaV2SearchResult: Sendable {
    /// Authorized-filterable records for the v2 data response.
    public let records: [(record: AriaV2MemoryRecord, score: Double)]
    /// Optional answer block from the packager (nil when answer:never or when
    /// confidence is WEAK / composedAnswer is unavailable).
    public let answerBlock: GLKAnswerBlock?
    /// Total post-anchor-exclusion hit count for the compact text header.
    /// Equals `packaged.totalCount` from the packager, or `records.count` for
    /// test fakes that skip the packager.
    public let totalCount: Int
    /// Names of the ranking stages that were unavailable or cut short during
    /// recall, carried verbatim from `GLKRecallResult.degradedStages`. Drives
    /// the "retrieval: degraded — <stage>…" compact text control line, the
    /// same line the S1 surface emits via ResultComposer.controlLines. Fakes
    /// default to empty (no degradation on empty-estate test estates).
    public let degradedStages: [String]
    /// False when the span rerank stage is not registered, which makes the
    /// ranking lexical-only.
    ///
    /// Discrimination reads this and caps a `.high` verdict down to `.medium`:
    /// a lexical-only ranking cannot justify high confidence, and reporting it
    /// as high tells the caller to trust an ordering that no dense signal
    /// informed. Defaults true so a fake that never sets it keeps the
    /// ordinary, fully-ranked behaviour.
    public let spanRerankRegistered: Bool

    public init(
        records: [(record: AriaV2MemoryRecord, score: Double)],
        answerBlock: GLKAnswerBlock?,
        totalCount: Int,
        degradedStages: [String] = [],
        spanRerankRegistered: Bool = true
    ) {
        self.records = records
        self.answerBlock = answerBlock
        self.totalCount = totalCount
        self.degradedStages = degradedStages
        self.spanRerankRegistered = spanRerankRegistered
    }
}
