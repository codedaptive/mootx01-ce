// The per-call withheld-by-sensitivity report.

import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

enum AriaV2Withheld {
    @TaskLocal static var call: AriaV2WithheldCall?

    static var enabled: Bool { get async { await call?.enabled ?? false } }
    static func record(_ count: Int) async { await call?.record(count) }

    /// A public GLK read over the recipe's real frame, run at the caller's
    /// instant `now`. Locus owns counting; locusOnly/internal with no trace
    /// limit performs no reward/usage writes.
    static func recall(kit: GeniusLocusKit, handle: EstateHandle, frame: LocusKit.RecallFrame, now: Date) async throws {
        guard await enabled else { return }
        let result = try await kit.recall(handle, GLKRecallRequest(
            frame: frame, mode: .locusOnly, scoring: .raw,
            limit: frame.limit ?? 50, fallback: .allowDegraded,
            traceLimit: nil, origin: .internal, subSpanScoring: .off), now: now)
        await record(result.withheldBySensitivity)
    }

    static func egress(_ result: JSONValue) async -> JSONValue {
        guard await enabled, let count = await call?.count,
              var root = result.objectValue, root["isError"] != .bool(true),
              var envelope = root["structuredContent"]?.objectValue,
              var meta = envelope["meta"]?.objectValue else { return result }
        meta["withheldBySensitivity"] = .integer(Int64(count))
        envelope["meta"] = .object(meta)
        root["structuredContent"] = .object(envelope)
        return .object(root)
    }
}
