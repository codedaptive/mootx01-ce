// HTTPReadAPI+Contradictions.swift
//
// Feature 12, Contradictions (MOOT_MGR_SPEC §17): `GET /api/lane/contradictions`
// lists the contradicts edges and conflicting facts through
// `moot_lens_contradiction`.

import LoopbackHTTP

extension HTTPReadAPI {
    /// Call `moot_lens_contradiction` with no arguments and answer
    /// `ContradictionsPayload`, through `laneToolResponse`.
    func contradictionsResponse() async -> HTTPResponse {
        await laneToolResponse(name: "moot_lens_contradiction", arguments: EmptyLaneArguments(),
                               payload: ContradictionsPayload.init(data:reply:))
    }
}
