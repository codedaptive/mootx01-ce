// HTTPServer+Lattice.swift

import Foundation
import GeniusLocusKit
import LocusKit
import LoopbackHTTP

extension HTTPServer {
    // MARK: - GET /api/lattice

    /// Return all active lattice addresses (udcCode) with drawer counts.
    ///
    /// Groups non-tombstoned drawers by their `udcCode`, omits empty-string and
    /// "000" unclassified sentinels, and returns the result sorted by count
    /// descending. On an estate read failure, returns HTTP 503 with an error
    /// field — NOT a fabricated empty-200. A `200 {"addresses":[]}` on a read
    /// fault is indistinguishable from a genuinely empty estate and would tell
    /// the client "no lattice" when the truth is "could not read the lattice".
    /// A genuinely empty estate (read succeeds, zero anchored drawers) still
    /// returns 200 with an empty array.
    ///
    /// Content-safety: only UDC/MDCC decimal codes and integer counts cross
    /// this surface (concepts §1.6). No drawer content is included.
    ///
    /// GET /api/lattice serves exactly this snapshot for the dispatcher's tooling
    /// estate. The 200 body's object keys are sorted and `/` is unescaped. The builder takes no
    /// transport, request or authentication.
    public static func latticeSnapshot(kit: GeniusLocusKit, estate: EstateHandle) async -> AriaReadSnapshot {
        do {
            let drawers: [Drawer] = try await kit.allDrawers(in: estate).filter { $0.tombstonedAt == nil }

            // Group by udcCode; omit empty-string and "000" unclassified sentinels.
            var counts: [String: Int] = [:]
            for d in drawers where !d.udcCode.isEmpty && d.udcCode != "000" {
                counts[d.udcCode, default: 0] += 1
            }

            // Sort by count descending, then by code ascending for determinism on ties.
            let addresses: [ARIALatticeAddress] = counts
                .map { (entry: (key: String, value: Int)) -> ARIALatticeAddress in
                    ARIALatticeAddress(code: entry.key, count: entry.value)
                }
                .sorted { (lhs: ARIALatticeAddress, rhs: ARIALatticeAddress) -> Bool in
                    if lhs.count != rhs.count { return lhs.count > rhs.count }
                    return lhs.code < rhs.code
                }

            let payload = ARIALatticePayload(addresses: addresses)
            // Sorted keys, `/` unescaped (SortedJSON): callers compare the served bytes.
            return AriaReadSnapshot(status: 200, body: try SortedJSON.encode(payload))
        } catch {
            Logging.stderr.log("GET /api/lattice estate read failed, returning 503: \(error)")
            // Surface the fault as a non-200 with an error field. Never a
            // fabricated empty-200 — that would be indistinguishable from a
            // genuinely empty estate.
            let body = Data(#"{"error":"lattice read failed","degraded":true}"#.utf8)
            return AriaReadSnapshot(status: 503, body: body)
        }
    }

    /// GET /api/lattice: 404 `{"error":"not_found"}` when the dispatcher has no
    /// tooling (community-only mode), else `latticeSnapshot` for its estate.
    static func latticeRoute(dispatcher: ARIA_MCPDispatcher) async -> HTTPResponse {
        guard let tooling = dispatcher.tooling else { return notFoundJSON() }
        return jsonResponse(await latticeSnapshot(kit: tooling.kit, estate: tooling.handle))
    }
}
