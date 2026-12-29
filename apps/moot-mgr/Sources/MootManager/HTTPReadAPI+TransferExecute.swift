// HTTPReadAPI+TransferExecute.swift
//
// Transfer (MOOT_MGR_SPEC §17, feature 9): `POST /api/lane/transfer/import-execute`
// and `/export-execute` run a plan the latest plan read of that direction
// offered. One handler serves both because they behave the same; they differ
// only in their direction, which names the tool, the action and the offer.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{"planToken"}` (otherwise 400 `invalid_request`
    /// with no lane call); then answer through `transferWriteResponse`, which
    /// requires the token offered under `key`: one call to
    /// `moot_community_transfer_<direction>_execute` with the token,
    /// `TransferExecutionPayload`, and a submitted job's id as the job offer.
    func transferExecuteResponse(direction: String, key: TransferOfferKey, body: Data) async -> HTTPResponse {
        guard let planToken = LaneStringFieldsBody.strings(body, keys: ["planToken"])?["planToken"]
        else { return Self.laneBadRequest("invalid_request") }
        let action = direction + "-execute"
        return await transferWriteResponse(tool: direction + "_execute", offered: key, id: planToken,
                                           arguments: TransferPlanTokenArguments(planToken: planToken)) { data in
            TransferExecutionPayload(action: action, state: data).map { ($0, Set([$0.jobId].compactMap { $0 })) }
        }
    }
}
