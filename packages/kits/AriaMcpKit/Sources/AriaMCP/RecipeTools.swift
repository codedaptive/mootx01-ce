import AriaMCPWire

// RecipeTools.swift
//
// Shared read-side helpers for the ARIA v2 lens and recall lowers:
// structured drawer hydration, the dense-row sensitivity gate, and
// grounding-term extraction for `moot_synthesize` (RecipeTools+GroundingTerms.swift). Tool descriptors live in the v2 catalog
// (`AriaV2SelectedCatalog`); nothing here is advertised in `tools/list`.
//
import Foundation
import GeniusLocusKit
import NeuronKit
import LocusKit
import CognitionKit

/// Namespace for the CognitionKit recipe tool surface. No instances.
enum RecipeTools {

    /// Fetch drawers by ID through the gated RecallFrame.
    ///
    /// THE EMPTY `filterChain` IS LOAD-BEARING, NOT AN ABSENT ARGUMENT.
    /// `BitmapEvaluator.insertDefaults` inserts `.sensitivityAtMost(.elevated)`
    /// so restricted/secret drawers never appear in the result.  Do NOT
    /// substitute the frameless `kit.getDrawers(in: handle, ids:hydrationLevel:)`.
    ///
    /// `filterChain` carries the CALLER's filter when the tool surface
    /// accepts one (connected recall passes it so walk-reachable rows cannot
    /// bypass the filter at render). Default structured hydration:
    /// content blobs are NOT loaded; recall-recipe content comes from the match.
    /// Pass `.full` when the caller needs `drawer.content` for bestSpan — the
    /// lens dense-field path uses `.full` so that normalizeValue operates on the
    /// real body rather than the empty string that structured hydration returns.
    /// Gated ids are ABSENT from the returned map — callers render opaque rows
    /// (id visible, subject withheld) for absent ids, which keeps the gate
    /// an accurate containment boundary without changing result counts.
    static func structuredDrawersByID(
        ids: [String], kit: GeniusLocusKit, handle: EstateHandle, filterChain: [Filter] = [],
        hydrationLevel: HydrationLevel = .structured
    ) async throws -> [String: Drawer] {
        guard !ids.isEmpty else { return [:] }
        let fetched = try await kit.getDrawers(in: handle, 
            ids: ids,
            matchingFrame: RecallFrame(filterChain: filterChain, hydrationLevel: hydrationLevel),
            hydrationLevel: hydrationLevel)
        return Dictionary(uniqueKeysWithValues: fetched.admissible.map { ($0.id, $0) })
    }
}
