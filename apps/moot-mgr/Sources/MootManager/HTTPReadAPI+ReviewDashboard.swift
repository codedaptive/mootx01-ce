// HTTPReadAPI+ReviewDashboard.swift
//
// The review center (MOOT_MGR_SPEC §17): `GET /api/lane/review` reads every
// review mode's status through `moot_community_review_dashboard`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Call `moot_community_review_dashboard` with no arguments once and answer
    /// `ReviewDashboardPayload`, through `laneCommunityResponse`. A dashboard that
    /// does not read is 502 `bad_response`.
    func reviewDashboardResponse() async -> HTTPResponse {
        await laneCommunityResponse(name: "moot_community_review_dashboard", arguments: EmptyLaneArguments()) { data, _ in
            ReviewDashboardPayload(state: data)
        }
    }
}
