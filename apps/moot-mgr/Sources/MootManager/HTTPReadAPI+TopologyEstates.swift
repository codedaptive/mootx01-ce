// HTTPReadAPI+TopologyEstates.swift: the `GET /api/topology/estates` read route.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer `GET /api/topology/estates`: one row per estate of the merged admin
    /// hosted list `GET /api/estates` serves (same rows, same order), each with
    /// its snapshot counts or pending. A failed snapshot read leaves that row
    /// pending; no hosted list gives `"estates":[]`.
    func topologyEstatesResponse() async -> HTTPResponse {
        await jsonResponse {
            let base = try await self.manager.estatesPayload()
            let hosted = EstateAdminPayload.merged(local: await self.admin?.payload(), daemon: base.admin)?.hosted ?? []
            var rows: [(entry: EstateAdminEntry, counts: TopologySnapshotCounts?)] = []
            for entry in hosted {
                rows.append((entry, await self.manager.topologySnapshotCounts(estate: entry.estateUUID)))
            }
            return TopologyEstatesPayload(hosted: rows)
        }
    }
}
