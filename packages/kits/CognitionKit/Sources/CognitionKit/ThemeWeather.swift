import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// ThemeWeather — the conscious "what's rising, what's fading" recipe
/// (Lens 2, Topics). Recall a set, and for each room compare its
/// historical presence (raw count) to its recent attention
/// (decay-weighted mass by capture time) via NeuronKit `themeWeather` —
/// momentum, not just presence.
///
/// Layer discipline (SPEC § 7 B-1/B-2): pure sequencing — recall via
/// GLK + NeuronKit `recencyWeight`/`themeWeather` (SubstrateML decay).
/// Read-only (B-6, I-6).
public enum ThemeWeather {

    /// Per-room momentum (heating positive, cooling negative), hottest
    /// first (ties by ascending room name). `halfLifeSeconds` sets how
    /// fast attention decays with age; `now` anchors the decay and is the
    /// instant the GLK recall runs at, so the result is a deterministic
    /// function of the inputs. Read-only; a
    /// recall failure propagates.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        halfLifeSeconds: Double,
        now: Date
    ) async throws -> [CategoryMomentum] {
        try await run(reads: kit, handle: handle, frame: frame, halfLifeSeconds: halfLifeSeconds, now: now)
    }

    /// Measure per-room attention momentum through the supplied reads.
    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        halfLifeSeconds: Double,
        now: Date
    ) async throws -> [CategoryMomentum] {
        let drawers = try await reads.recall(handle, frame, now: now)

        var raw: [String: Double] = [:]
        var weighted: [String: Double] = [:]
        for drawer in drawers {
            let elapsed = max(now.timeIntervalSince(drawer.filedAt), 0)
            raw[drawer.parentNodeId, default: 0] += 1
            weighted[drawer.parentNodeId, default: 0] += NeuronKit.recencyWeight(
                elapsedSeconds: elapsed, halfLifeSeconds: halfLifeSeconds)
        }

        // Sorted parentNodeId keys give the lens a deterministic category order.
        let categories = raw.keys.sorted().map { nodeId in
            (category: nodeId, rawCount: raw[nodeId]!, weightedMass: weighted[nodeId] ?? 0)
        }
        return NeuronKit.themeWeather(categories: categories)
    }
}
