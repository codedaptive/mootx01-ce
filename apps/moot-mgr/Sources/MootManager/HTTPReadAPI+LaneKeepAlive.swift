// HTTPReadAPI+LaneKeepAlive.swift
//
// The manager-lane keep-alive on the read API (S-555; MOOT_MGR_SPEC §17
// feature 1): the resident host starts it, and `GET /api/lane` serves its
// cached status.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Start the 5-second automatic lane check. The resident host calls this once
    /// the API is up; `stop()` stops it.
    func startLaneKeepAlive() async {
        await laneKeepAlive.start()
    }

    /// `GET /api/lane`: 200 with the last cached lane status. It never calls the
    /// lane client, so a read sends nothing to the daemon.
    func laneConnectionResponse() async -> HTTPResponse {
        do {
            return .json(status: 200, body: try APIJSON.encode(LaneConnectionPayload(await laneKeepAlive.latest())))
        } catch {
            return .json(status: 500, body: Data(#"{"error":"internal"}"#.utf8))
        }
    }
}
