// HTTPServer+SideChannelResponse.swift

import Foundation
import LoopbackHTTP

extension HTTPServer {
    /// The 404 `{"error":"not_found"}` the side-channel GETs answer when their
    /// source is absent.
    static func notFoundJSON() -> HTTPResponse {
        HTTPResponse(
            status: 404,
            headers: ["Content-Type": "application/json"],
            body: Data(#"{"error":"not_found"}"#.utf8)
        )
    }

    /// A snapshot served as an `application/json` HTTP response.
    static func jsonResponse(_ snapshot: AriaReadSnapshot) -> HTTPResponse {
        HTTPResponse(status: snapshot.status, headers: ["Content-Type": "application/json"], body: snapshot.body)
    }
}
