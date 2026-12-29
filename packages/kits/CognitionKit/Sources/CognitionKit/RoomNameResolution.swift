import GeniusLocusKit
import LocusKit

/// Room display-name resolution shared by the recall recipes (SPEC § 4.10).
///
/// Every recall row's `room` is the display name of the drawer's parent node,
/// resolved through `RecipeEstateReads.resolveNodeNames(_:parentNodeIds:)`, and
/// `""` when the parent node id is missing, empty or unknown to the estate.
/// Every resolver call in the recall recipes goes through this namespace, so
/// no nil or empty parent id ever reaches the resolver and the resolver is not
/// called for an empty id list.
enum RoomNameResolution {

    /// The resolver's answer: parent node id, in the spelling supplied, to its
    /// wing and room display names. Ids the estate does not know are absent.
    typealias NodeNames = [String: (wing: String, room: String)]

    /// The parent node ids worth resolving: nil and empty ids dropped,
    /// duplicates removed, sorted ascending so the resolver input is
    /// deterministic.
    ///
    /// - Parameter parentNodeIds: the rows' parent node ids, in any order.
    /// - Returns: the distinct non-empty ids, sorted.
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

    /// Resolves the rows' parent node ids against the estate behind `handle`.
    /// A resolver failure propagates.
    ///
    /// - Parameters:
    ///   - kit: the estate reads; production passes the GeniusLocusKit actor.
    ///   - handle: the open estate.
    ///   - parentNodeIds: the rows' parent node ids; nil and empty are dropped.
    /// - Returns: the display names by parent node id; `[:]` when no id is left.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle, or any
    ///   estate read error.
    static func resolve(
        kit: some RecipeEstateReads,
        handle: EstateHandle,
        parentNodeIds: [String?]
    ) async throws -> NodeNames {
        try await resolve(parentNodeIds) { ids in
            try await kit.resolveNodeNames(handle, parentNodeIds: ids)
        }
    }

    /// The room display name for one parent node id.
    ///
    /// - Parameters:
    ///   - parentNodeId: the row's parent node id, possibly nil or empty.
    ///   - names: the resolved names from `resolve`.
    /// - Returns: the room display name, or `""` when the id is nil, empty or
    ///   unknown.
    static func room(_ parentNodeId: String?, in names: NodeNames) -> String {
        guard let parentNodeId, !parentNodeId.isEmpty else { return "" }
        return names[parentNodeId]?.room ?? ""
    }

    /// The span hit a row built from `hit` carries: the hit's GLK span hit,
    /// or nil when the hit carried no drawer. A drawer-less hit is a withheld
    /// row, and a withheld row carries no span (S-510).
    static func spanHit(of hit: RecallHit) -> SpanRerankHit? {
        hit.drawer == nil ? nil : hit.spanHit
    }

    /// The span hits of `hits` by hit id, for recipes whose rows are rebuilt
    /// from candidates that no longer carry the hit. Only hits with a span
    /// under `spanHit(of:)` are kept; of those, the first per id wins.
    static func spanHitsByID(_ hits: some Sequence<RecallHit>) -> [String: SpanRerankHit] {
        Dictionary(hits.compactMap { hit in spanHit(of: hit).map { (hit.id, $0) } },
                   uniquingKeysWith: { first, _ in first })
    }

    /// Projects recall hits to `PreciseMatch` rows in hit order: the room is
    /// the parent node's display name (`""` when unknown), the content the
    /// drawer body, the score the fused `score.final`, the event time and span
    /// hit those of the hit (both nil for a withheld, drawer-less hit). Shaped
    /// (balanced and preset), similar and transcript recall all project
    /// through here.
    ///
    /// - Parameters:
    ///   - hits: the GLK recall hits, in rank order.
    ///   - nodeNames: the resolved names for the hits' parent nodes.
    /// - Returns: one match per hit, same order.
    static func preciseMatches(hits: [RecallHit], nodeNames: NodeNames) -> [PreciseMatch] {
        hits.map { hit in
            PreciseMatch(
                id: hit.id,
                room: room(hit.drawer?.parentNodeId, in: nodeNames),
                content: hit.drawer?.content ?? "",
                score: Double(hit.score.final),
                eventTime: hit.drawer?.eventTime,
                spanHit: spanHit(of: hit))
        }
    }

    /// Projects a selected-signal read to `PreciseMatch` rows. Only a
    /// `"sources"` result yields rows; the item's `room` is a raw parent node
    /// id and is replaced by its display name (`""` when unknown). A
    /// selected-signal item carries no drawer or recall hit, so no row carries
    /// an event time or a span hit.
    /// The `SignalReadResult` itself is left untouched.
    ///
    /// - Parameters:
    ///   - result: the selected-signal read.
    ///   - nodeNames: the resolved names for the items' parent node ids.
    /// - Returns: one match per item for a sources result, else empty.
    static func signalMatches(_ result: SignalReadResult, nodeNames: NodeNames) -> [PreciseMatch] {
        (result.resultKind == "sources" ? result.items : []).map { item in
            PreciseMatch(id: item.id, room: room(item.room, in: nodeNames),
                         content: item.content, score: item.score, eventTime: nil, spanHit: nil)
        }
    }
}
