// HTTPReadAPI+LaneBadRequest.swift
//
// How a gated lane route (HTTPReadAPI+LaneRoutes.swift) refuses a request
// before any lane call: a bad body, a bad file name, an id nothing offered, or
// a path that cannot become a bookmark. The refusal names only its code, never
// the value refused.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// 400 `{"error": code}`. `code` is one of moot-mgr's own fixed codes
    /// (`invalid_request`, `invalid_file_name`, `invalid_path`).
    static func laneBadRequest(_ code: String) -> HTTPResponse {
        .json(status: 400, body: Data("{\"error\":\"\(code)\"}".utf8))
    }
}
