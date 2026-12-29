// HTTPReadAPI+TopologyLevel.swift: the `GET /api/graph` level dispatch.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer `GET /api/graph`: `level` absent or `full` serves the full graph
    /// payload; `wings`, `wing` and `room` serve the v4 level payload; any other
    /// level, or `wing`/`room` without a `focus`, is a 400
    /// `{"error":"unknown topology level"}` or `{"error":"topology focus required"}`.
    /// A store read failure is a 500. `now` stamps the full payload's `snapshotTs`.
    func graphResponse(query: String, now: Date) async -> HTTPResponse {
        let estate = Self.queryValue("estate", in: query)
        let level: TopologyLevel?
        do {
            level = try TopologyLevel.parse(level: Self.queryValue("level", in: query),
                                            focus: Self.queryValue("focus", in: query))
        } catch {
            return .json(status: 400, body: Data("{\"error\":\"\(error.rawValue)\"}".utf8))
        }
        guard let level else {
            return await jsonResponse { try await self.manager.graphPayload(now: now, estate: estate) }
        }
        return await jsonResponse { try await self.manager.topologyLevelPayload(estate: estate, level: level) }
    }
}
