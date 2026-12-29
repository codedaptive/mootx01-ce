// HTTPReadAPI+EstateAction.swift
//
// What the estate write routes (MOOT_MGR_SPEC §17, feature 2) share: one
// `moot_community_estate_*` call answered as `EstateActionPayload`. A write
// starts with `estateOffers.startingWrite()` (offers cleared, a new generation,
// one more write in flight) in the same actor turn as its route's id check,
// before any await. After the call, whatever the outcome, it ends with
// `finishingWrite(_:startedAt:)`: it records what its reply's lifecycle state
// offers only when no later write began, and a reply with no state that reads
// (an envelope-only reply, a refusal, a failed call) offers nothing. So no
// choice or plan from before the write can run after it.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Start a write in `estateOffers`, call `moot_community_estate_<action>`
    /// with `arguments` once, finish the write with the reply's lifecycle state
    /// (none when it has no state that reads), and answer `EstateActionPayload`
    /// with `action` and `target`, through `laneCommunityResponse`. An
    /// envelope-only reply (an empty state object) answers with no `lifecycle`;
    /// a state that does not read is 502 `bad_response`.
    func estateActionResponse(action: String, target: String, arguments: some Encodable & Sendable) async
        -> HTTPResponse {
        estateOffers = estateOffers.startingWrite()
        let startedAt = estateOffers.generation
        var replied: EstateLifecyclePayload?
        let response = await laneCommunityResponse(name: "moot_community_estate_" + action,
                                                   arguments: arguments) { data, _ in
            guard (try? JSONSerialization.jsonObject(with: data) as? [String: Any])?.isEmpty != true else {
                return EstateActionPayload(action: action, target: target, lifecycle: nil)
            }
            replied = EstateLifecyclePayload(state: data)
            return replied.map { EstateActionPayload(action: action, target: target, lifecycle: $0) }
        }
        estateOffers = estateOffers.finishingWrite(replied, startedAt: startedAt)
        return response
    }
}
