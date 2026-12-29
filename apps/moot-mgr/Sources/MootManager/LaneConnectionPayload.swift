// LaneConnectionPayload.swift
//
// The body of `GET /api/lane`: the cached manager-lane status, metadata only
// (a state, a code from a fixed list, a retry delay, a timestamp). It carries
// no record text, no key material and no token.
//
// The error code is filtered. Whatever answers on the lane port chooses the
// code in a refusal it sends, and this read is unauthenticated, so only codes
// in `ManagerLaneKnownCodes` pass; any other code is reported as `refused`. The
// gated `POST /api/control/lane/*` reply (`LaneControlResult`) keeps the code as sent.

import Foundation

/// `GET /api/lane`'s JSON. `state` is `not_checked` before the first check or
/// verb; otherwise `state`, `error` and `retryAfterSeconds` are the lane verbs'
/// own (`LaneControlResult`), with `error` limited to `ManagerLaneKnownCodes`. Nil fields
/// are left out.
struct LaneConnectionPayload: Encodable, Equatable {
    let state: String
    let error: String?
    let retryAfterSeconds: Int?
    let checkedAt: String?
    let automatic: Bool

    init(_ status: ManagerLaneKeepAliveStatus) {
        if let outcome = status.outcome {
            let result = LaneControlResult(outcome)
            state = result.state
            error = result.error.map(ManagerLaneKnownCodes.filter)
            retryAfterSeconds = result.retryAfterSeconds
        } else {
            state = "not_checked"
            error = nil
            retryAfterSeconds = nil
        }
        checkedAt = status.checkedAt.map { MootManager.iso8601String(from: $0) }
        automatic = status.automatic
    }
}
