import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// TemporalRecall — the query-date window recipe. No lane reads the QUERY's
/// date. This recipe is that reading (SPEC ascent). Pure sequencing: the parse
/// and window math live in NeuronKit.QueryDateWindow, and the recipe owns no
/// algorithm.
///   a. WINDOW RESOLUTION: explicit `from`/`to` arguments win; else
///      `NeuronKit.parseQueryDateExpression(query)`. Month-only expressions
///      ("in July") expand against the coarse pool's own event-time year
///      span, so the estate's timeline, not a clock, supplies the candidate
///      years (deterministic; no Date() anywhere).
///   b. GLK FETCH: the same coarse, high-recall, body-free grab as
///      PreciseRecall (.unionBest, .raw), with a wider default pool: the
///      window is the discriminator here, so recall must deliver material
///      for it to act on.
///   c. WINDOW APPLICATION: loose — stable re-rank, window membership as
///      the primary key and coarse rank as the tie-break; nothing dropped.
///      tight — filter to the window, coarse order retained.
///   d. LATE HYDRATION of the surviving `limit` rows only.
/// Read-only, deterministic (I-6).
public enum TemporalRecall {

    /// Default coarse pool. Wider than PreciseRecall's 30: the date window
    /// discriminates cheaply, so the grab errs toward recall.
    public static let defaultPool = 120

    /// Sliding-window hard cap (ruling Q2): the window may widen ±1 day at a
    /// time while members < limit, never beyond ±10 days.
    public static let maxPadDays = 10

    /// Member re-rank ceiling: at most this many in-window members are
    /// hydrated and affinity-folded (a month window over a dated grab can
    /// admit hundreds; the fold must stay bounded). Members beyond the cap
    /// keep coarse order after the folded block, within their pad tier.
    public static let rerankCap = 200

    /// Parses the fixed "YYYY-MM-DDTHH:MM:SSZ" bound shape to a Date.
    /// Deterministic (fixed UTC grammar, no locale, no clock).
    static func isoDate(_ iso: String) -> Date? {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime]
        return f.date(from: iso)
    }

    /// Fixed UTC ISO8601 rendering for drawer event times (no fractional
    /// seconds — the same wire shape the import boundary accepts).
    static func isoString(_ date: Date) -> String {
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = TimeZone(identifier: "UTC")!
        let c = cal.dateComponents([.year, .month, .day, .hour, .minute, .second], from: date)
        return String(format: "%04d-%02d-%02dT%02d:%02d:%02dZ",
                      c.year!, c.month!, c.day!, c.hour!, c.minute!, c.second!)
    }

    /// Parses an explicit from/to argument: a bare date expands to the day's
    /// bound (start for `from`, end for `to`); a full datetime passes through.
    /// Internal, not private, so a direct test can pin the strict-shape contract.
    internal static func explicitBound(_ raw: String, isFrom: Bool) throws -> String {
        // from/to come from the public tool surface, and shiftISODay force-unwraps
        // the digits it parses. A malformed value must be rejected here. Every
        // character position is checked, so only the exact "YYYY-MM-DD" and
        // "YYYY-MM-DDTHH:MM:SSZ" shapes pass, and only with ASCII digits.
        func matchesShape(_ s: String, _ shape: String) -> Bool {
            guard s.count == shape.count else { return false }
            for (c, template) in zip(s, shape) {
                if template == "9" {
                    guard c.isASCII, c.isNumber else { return false }
                } else {
                    guard c == template else { return false }
                }
            }
            return true
        }
        if matchesShape(raw, "9999-99-99") {
            return raw + (isFrom ? "T00:00:00Z" : "T23:59:59Z")
        }
        if matchesShape(raw, "9999-99-99T99:99:99Z") {
            return raw
        }
        throw TemporalRecallError.invalidExplicitWindow(raw)
    }

    /// Runs temporal recall. See the type comment for the ascent.
    ///
    /// - Parameters mirror PreciseRecall where shared; `from`/`to` are the
    ///   explicit window override (either or both; explicit wins over parse),
    ///   `mode` is loose (boost) or tight (filter). `now` is the caller's
    ///   instant: every GLK recall the recipe makes runs at it; GLK uses it
    ///   for the lanes, the fetch window and the trace stamps. The query-date
    ///   window never reads it.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        query: String,
        filter: LocusKit.Filter,
        limit: Int,
        pool: Int = defaultPool,
        mode: TemporalWindowMode = .loose,
        from: String? = nil,
        to: String? = nil,
        grab: TemporalGrab = .pool,
        now: Date
    ) async throws -> TemporalRecallOutcome {
        try await run(reads: kit, handle: handle, query: query, filter: filter, limit: limit,
                      pool: pool, mode: mode, from: from, to: to, grab: grab, now: now)
    }
}
