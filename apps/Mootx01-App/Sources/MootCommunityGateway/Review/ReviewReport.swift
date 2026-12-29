import Foundation

// MARK: - ReviewKit models  (the Review Center's typed contract)
//
// The value types the four review builders produce and the review views,
// review-prep worker, and moot-mgr panes consume: ReviewKind, ReviewSurface,
// ReviewItemStatus, ReviewProvenance, ReviewItem, ReviewSection and ReviewReport,
// each in its own file. These files are the cross-consumer contract: adding a
// case or a field to one is a change every consumer sees, so the shapes are
// deliberately narrow and additive-friendly.
//
// Three properties hold for every one of these types:
//
//  1. Pure data. No estate access, no clock reads, no lens math. A report is
//     built by aggregating responses from EXISTING ARIA surfaces (the five
//     reasoning lenses plus memory/fact/journal reads) — nothing here computes
//     a score of its own.
//  2. Provenance is mandatory. Every ReviewItem names the exact ARIA tool that
//     produced it and carries the verbatim response line it was parsed from, so
//     a consumer can always answer "where did this come from?" without a second
//     query. The moot-mgr lineage pane is built on this.
//  3. Honest emptiness. A section whose surface returned nothing (or refused)
//     carries a `notice` explaining why and an empty `items` array. Nothing in
//     this layer ever synthesizes a plausible-looking item to fill a gap.
//
// Localization: section titles, drift-measure item titles and app-authored
// `review.notice.*` notices carry localization KEYS resolved by the view layer.
// Other item titles and free-text substrate output (`detail`, refusal/empty
// notices) are estate DATA, not UI copy, and are shown as-is.

// MARK: - ReviewReport

/// One built review. The unit the review views render, the review-prep worker
/// prepares, and moot-mgr displays lineage for.
public struct ReviewReport: Codable, Sendable, Equatable {
    public let kind: ReviewKind
    /// The `now` the builder was given — never a clock read inside the builder.
    public let generatedAt: Date
    /// The span the review covers. `dashboard` uses the unbounded window.
    public let window: ReviewWindow
    public let sections: [ReviewSection]

    public init(kind: ReviewKind, generatedAt: Date, window: ReviewWindow, sections: [ReviewSection]) {
        self.kind = kind
        self.generatedAt = generatedAt
        self.window = window
        self.sections = sections
    }

    /// True when no section produced an item. An empty report is still a VALID
    /// report — an empty estate must round-trip and render, not fail.
    public var isEmpty: Bool { sections.allSatisfy { $0.items.isEmpty } }

    /// Total items across all sections.
    public var itemCount: Int { sections.reduce(0) { $0 + $1.items.count } }

    /// Every distinct surface that contributed an item, in `ReviewSurface`
    /// declaration order. Used by the moot-mgr lineage pane.
    public var contributingSurfaces: [ReviewSurface] {
        let used = Set(sections.flatMap { $0.items.map(\.provenance.surface) })
        return ReviewSurface.allCases.filter { used.contains($0) }
    }

    // MARK: Wire coders
    //
    // Dates cross the wire as ISO8601 TEXT, matching the substrate's date
    // convention (TEXT/ISO8601, never a REAL epoch). Consumers MUST use these
    // rather than a default JSONEncoder, whose `.deferredToDate` strategy emits
    // epoch doubles.
    //
    // RESOLUTION IS WHOLE SECONDS. ISO8601 here carries no fractional part, so a
    // report built with a sub-second instant does not survive an encode/decode
    // round-trip byte-identically — the fraction is dropped. This matches every
    // instant the estate itself emits (`filed=`, journal stamps) and every
    // instant `ReviewSchedule` produces, all of which are whole seconds. Callers
    // that need round-trip identity (report diffing, cache keys) must pass a
    // whole-second `now`; passing `Date()` straight through is fine for display
    // but will not compare equal after a round-trip.

    public static func makeEncoder() -> JSONEncoder {
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        // Sorted keys so a serialized report is byte-stable for the same input —
        // required for diffing reports and for fixture-based tests.
        encoder.outputFormatting = [.sortedKeys]
        return encoder
    }

    public static func makeDecoder() -> JSONDecoder {
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .iso8601
        return decoder
    }
}
