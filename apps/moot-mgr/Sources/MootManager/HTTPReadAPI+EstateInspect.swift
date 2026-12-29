// HTTPReadAPI+EstateInspect.swift
//
// Feature 2, Estate setup (MOOT_MGR_SPEC §17): `GET /api/lane/estate` reads the
// estate's lifecycle state through `moot_community_estate_inspect`: the state,
// any migration plan, the recovery choices and a running operation's progress.
// The state it reads becomes `estateOffers` only when no estate write overlapped
// the read (`EstateOffers.readToken`, `recording(_:readAt:)`).

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Take `estateOffers.readToken`, call `moot_community_estate_inspect` with
    /// no arguments once and answer `EstateLifecyclePayload`, through
    /// `laneCommunityResponse`. A state that reads is recorded in `estateOffers`;
    /// a reply that does not read (a failed call, a refusal, no state that
    /// reads) is a 502 and records nothing offered. Both record with that token,
    /// so the record is kept only when no write was in flight at the start or at
    /// the record and none began in between.
    func estateInspectResponse() async -> HTTPResponse {
        let token = estateOffers.readToken
        var read = false
        let response = await laneCommunityResponse(name: "moot_community_estate_inspect",
                                                   arguments: EmptyLaneArguments()) { data, _ in
            let lifecycle = EstateLifecyclePayload(state: data)
            if let lifecycle {
                estateOffers = estateOffers.recording(lifecycle, readAt: token)
                read = true
            }
            return lifecycle
        }
        if !read { estateOffers = estateOffers.recording(nil, readAt: token) }
        return response
    }
}
