// HTTPReadAPI+FactReviewList.swift
//
// Feature 13, Fact review (MOOT_MGR_SPEC §17.3): `GET /api/lane/facts` lists the
// provisional facts through `moot_fact_search`.

import LoopbackHTTP

extension HTTPReadAPI {
    /// Call `moot_fact_search` with `filter: provisional` and answer
    /// `FactReviewListPayload`, through `laneToolResponse`.
    func factReviewListResponse() async -> HTTPResponse {
        await laneToolResponse(name: "moot_fact_search", arguments: FactReviewListArguments(),
                               payload: FactReviewListPayload.init(data:reply:))
    }
}
