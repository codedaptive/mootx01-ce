import Foundation
import AriaMCPWire

// MARK: - ReviewBuilder  (the protocol the four builders conform to)
//
// The builders are DashboardReviewBuilder, MorningReviewBuilder,
// EndOfDayReviewBuilder and WeeklyReviewBuilder, each in its own file; the
// shared section funnel is ReviewBuilder+Sections.swift and the shared argument
// builders are ReviewBuilder+Arguments.swift.
//
// A builder reads existing ARIA surfaces through `ReviewSurfaceReading` and
// assembles a `ReviewReport`. It performs NO lens math: every number in a report
// was computed by a lens and decoded from its v2 data object.
//
// Three invariants hold for all four builders, and the tests assert each:
//
//  1. Deterministic. `now` is a parameter; no builder reads the clock. Same
//     `now` + same responses ⇒ byte-identical report.
//  2. Non-throwing. A refused or undecodable primary surface becomes a section
//     notice. Refused fact-id lookups keep the lens's id-less items with a
//     warning; neither failure prevents the rest of the report from building.
//  3. Provenance-complete. Every emitted item names the tool that produced it
//     and identifies its structured row.

// MARK: - ReviewBuilder

/// Builds one kind of review.
public protocol ReviewBuilder: Sendable {
    /// Which review this builder produces. Matches the `kind` of every report
    /// it returns.
    var kind: ReviewKind { get }
    /// The knobs this builder reads.
    var configuration: ReviewConfiguration { get }
    /// The window arithmetic this builder uses.
    var schedule: ReviewSchedule { get }

    /// Build the report.
    ///
    /// - Parameters:
    ///   - now: the instant the review is "as of". Injected — never `Date()`.
    ///   - reader: the read seam. Production passes `MootToolCallingReviewReader`.
    /// - Returns: a report, always. Never throws; degraded surfaces become notices.
    func build(now: Date, reader: any ReviewSurfaceReading) async -> ReviewReport
}
