import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension BitmapEvaluator {
    // MARK: - Ordering

    static func tieBodies(
        _ drawers: [Drawer], ordering: Ordering, store: DrawerStore
    ) async throws -> [Data: String] {
        switch ordering {
        case .byRoomAsc:
            return [:]
        case .byEventTimeAsc, .byEventTimeDesc:
            let ids = Dictionary(grouping: drawers, by: \.eventTime).values
                .filter { $0.count > 1 }
                .flatMap { $0.filter { $0.content.utf8.isEmpty }.map(\.id) }
            guard !ids.isEmpty else { return [:] }
            // Exact id bytes avoid String's canonical equivalence merging distinct rows.
            // Bodies are sort keys only; duplicate store rows keep their first body.
            return Dictionary(
                try await store.getDrawers(ids: ids, hydrationLevel: .full)
                    .map { (Data($0.id.utf8), $0.content) },
                uniquingKeysWith: { first, _ in first }
            )
        }
    }

    static func sort(
        _ drawers: [Drawer], ordering: Ordering,
        nodeNames: [String: (wing: String, room: String)],
        contentByID: [Data: String]
    ) -> [Drawer] {
        // Time ties use content before id: content matches across estate builds,
        // while ids are minted per build. All three keys follow the direction.
        // Event time is the only clock recall orders by; saved time belongs to the audit log.
        // Tied rows holding empty content use a batched body read as a sort key;
        // if a row is absent from the read, its held content remains the key.
        // The returned rows retain their held content, independently of the sort key.
        // UTF-8 comparisons preserve byte distinctions that String canonical
        // equivalence erases, matching Rust's byte order for every text key.
        // Room ordering uses the display name, then id, both ascending.
        switch ordering {
        case .byEventTimeDesc:
            return drawers.sorted {
                if $0.eventTime != $1.eventTime { return $0.eventTime > $1.eventTime }
                let c0 = $0.content.utf8.isEmpty ? contentByID[Data($0.id.utf8)] ?? $0.content : $0.content
                let c1 = $1.content.utf8.isEmpty ? contentByID[Data($1.id.utf8)] ?? $1.content : $1.content
                if !c0.utf8.elementsEqual(c1.utf8) {
                    return c1.utf8.lexicographicallyPrecedes(c0.utf8)
                }
                return $1.id.utf8.lexicographicallyPrecedes($0.id.utf8)
            }
        case .byEventTimeAsc:
            return drawers.sorted {
                if $0.eventTime != $1.eventTime { return $0.eventTime < $1.eventTime }
                let c0 = $0.content.utf8.isEmpty ? contentByID[Data($0.id.utf8)] ?? $0.content : $0.content
                let c1 = $1.content.utf8.isEmpty ? contentByID[Data($1.id.utf8)] ?? $1.content : $1.content
                if !c0.utf8.elementsEqual(c1.utf8) {
                    return c0.utf8.lexicographicallyPrecedes(c1.utf8)
                }
                return $0.id.utf8.lexicographicallyPrecedes($1.id.utf8)
            }
        case .byRoomAsc:
            return drawers.sorted {
                let r0 = nodeNames[$0.parentNodeId]?.room ?? ""
                let r1 = nodeNames[$1.parentNodeId]?.room ?? ""
                if !r0.utf8.elementsEqual(r1.utf8) {
                    return r0.utf8.lexicographicallyPrecedes(r1.utf8)
                }
                return $0.id.utf8.lexicographicallyPrecedes($1.id.utf8)
            }
        }
    }
}
