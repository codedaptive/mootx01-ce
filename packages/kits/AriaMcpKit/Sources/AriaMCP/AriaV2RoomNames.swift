// AriaV2RoomNames.swift
//
// Room display-name resolution for the v2 lenses. AriaMcpKit cannot reach
// CognitionKit's internal RoomNameResolution, so this namespace carries the
// same rule for the calls routed through it: nil and empty parent node ids are
// dropped, duplicates removed, the rest sorted ascending, and the resolver is
// not called at all when none remain. Other call sites in this kit reach
// `resolveNodeNames` directly and do not get this rule.

import GeniusLocusKit

/// Room display-name resolution for the v2 lenses: cleaning the parent node
/// ids a call hands to `GeniusLocusKit.resolveNodeNames(_:parentNodeIds:)`.
///
/// A call routed through this namespace drops nil and empty parent ids, removes
/// duplicates, sorts the rest ascending, and skips the resolver when none
/// remain. Its one caller is the recall-lens projected rows
/// (`AriaV2GeniusLocusRecallLensAuthority.projectedResult` in
/// `AriaV2GeniusLocusRecallLensAuthority+ProjectedResult.swift`); other v2 resolver calls do not use it.
enum AriaV2RoomNames {

    /// The resolver's answer: parent node id, in the spelling supplied, to its
    /// wing and room display names. Ids the estate does not know are absent.
    typealias NodeNames = [String: (wing: String, room: String)]

    /// The parent node ids worth resolving: nil and empty ids dropped,
    /// duplicates removed, sorted ascending so the resolver input is
    /// deterministic.
    ///
    /// - Parameter parentNodeIds: the rows' parent node ids, in any order.
    /// - Returns: the distinct non-empty ids, sorted ascending.
    static func parentNodeIDs(_ parentNodeIds: [String?]) -> [String] {
        Set(parentNodeIds.compactMap { $0 }.filter { !$0.isEmpty }).sorted()
    }

    /// Resolves the cleaned ids through `resolver`, which is called only when
    /// the cleaned list is non-empty.
    ///
    /// - Parameters:
    ///   - parentNodeIds: the rows' parent node ids; cleaned by `parentNodeIDs(_:)`.
    ///   - resolver: the name lookup, handed the cleaned ids.
    /// - Returns: the resolver's map, or `[:]` when there is nothing to resolve.
    /// - Throws: whatever `resolver` throws, unchanged.
    static func resolve(
        _ parentNodeIds: [String?],
        using resolver: ([String]) async throws -> NodeNames
    ) async throws -> NodeNames {
        let ids = parentNodeIDs(parentNodeIds)
        return ids.isEmpty ? [:] : try await resolver(ids)
    }

    /// Resolves the rows' parent node ids against the estate behind `handle`,
    /// through `kit.resolveNodeNames(_:parentNodeIds:)`. A resolver failure
    /// propagates unchanged.
    ///
    /// - Parameters:
    ///   - kit: the composition layer that owns the estate.
    ///   - handle: the open estate.
    ///   - parentNodeIds: the rows' parent node ids; nil, empty and duplicate
    ///     ids are cleaned before the call, and the call is skipped when none
    ///     remain.
    /// - Returns: the display names by parent node id; `[:]` when no id is left.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle, or any
    ///   estate read error.
    static func resolve(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        parentNodeIds: [String?]
    ) async throws -> NodeNames {
        try await resolve(parentNodeIds) { ids in
            try await kit.resolveNodeNames(handle, parentNodeIds: ids)
        }
    }
}
