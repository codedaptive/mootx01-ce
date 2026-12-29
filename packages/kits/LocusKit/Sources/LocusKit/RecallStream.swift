import Foundation

/// Paged async sequence of recall results. Per spec § 7.8.4.
///
/// The first page is produced synchronously when iteration begins
/// (spec § 7.4 — "first page synchronous"). Subsequent pages are
/// produced lazily on each call to `next()`. The final page has
/// `RecallPage.isLast == true`; every earlier page is `false`.
///
/// `HydrationLevel` is applied at page-emission time:
/// `.bitmapOnly` strips the `content` field so callers receive only
/// the bitmap / metadata surface (spec § 7.3 lightest tier);
/// `.structured` and `.full` return the row unchanged. No blob tier
/// exists, so `.full` and `.structured` are the same here.
///
/// This sequence carries already-fetched rows: the constructor takes a
/// pre-filtered `[Drawer]`, and pages are not streamed from `DrawerStore`.
/// The page boundary contract (`pageIndex`, `isLast`, hydration semantics)
/// matches the spec.
public struct RecallStream: AsyncSequence, Sendable {
    public typealias Element = RecallPage

    /// Default rows per page when `RecallFrame.limit` is nil. Per
    /// spec § 7.8.4 — implementation default is 50.
    public static let defaultPageSize = 50

    private let rows: [Drawer]
    private let pageSize: Int
    private let hydrationLevel: HydrationLevel

    /// Named internal-read failures that occurred while `Estate.recall`
    /// produced this stream. EMPTY for a genuine result (every internal
    /// read succeeded — including the genuine-empty estate, where the
    /// reads succeeded and simply matched no rows). NON-EMPTY only when
    /// an internal read (`liveRows`, room-fingerprints, room-drawer-read,
    /// or the bitmap evaluator) FAILED and its rows were dropped: in that
    /// case `rows` may be empty for a reason OTHER than "no matches," and
    /// this array names which stage failed so a consumer can tell a FAILED
    /// recall from a GENUINE-EMPTY estate. Spec § 7.8.1.
    ///
    /// Stage identifiers (stable, cross-port):
    /// - `locus.liveRows.readFailed` — the bounded corpus scan failed.
    /// - `locus.roomFingerprints.readFailed` — the room-fingerprint
    ///   enumeration failed (fingerprint-pruning path).
    /// - `locus.roomDrawerRead.readFailed` — a surviving room's drawer
    ///   read failed (fingerprint-pruning path).
    /// - `locus.bitmapEval.failed` — `BitmapEvaluator.evaluate` threw.
    ///
    /// `recall` is non-throwing per spec § 7.8.1, so this field — not a
    /// thrown error — is the channel by which an internal-read failure
    /// reaches the caller. The GLK `RecallDirector` merges these into
    /// `GLKRecallResult.degradedStages`.
    public let degradedStages: [String]
    /// Default-sensitivity exclusions from the already-retrieved candidate set.
    public let withheldBySensitivity: Int

    /// Constructed by `Estate.recall`. `pageSize` is clamped to at
    /// least 1 — a non-positive page size would loop forever or
    /// produce zero-row pages with `isLast == false`, both of which
    /// violate the spec § 7.8.4 contract.
    ///
    /// `degradedStages` defaults to `[]`, so a stream with no failed internal reads
    /// need not pass it.
    internal init(
        rows: [Drawer],
        pageSize: Int = RecallStream.defaultPageSize,
        hydrationLevel: HydrationLevel = .structured,
        degradedStages: [String] = [],
        withheldBySensitivity: Int = 0
    ) {
        self.rows = rows
        // `Swift.max` is qualified so that a `max` member of an enclosing
        // type cannot shadow the global function.
        self.pageSize = Swift.max(1, pageSize)
        self.hydrationLevel = hydrationLevel
        self.degradedStages = degradedStages
        self.withheldBySensitivity = withheldBySensitivity
    }

    public func makeAsyncIterator() -> AsyncIterator {
        AsyncIterator(rows: rows, pageSize: pageSize, hydrationLevel: hydrationLevel)
    }
}
