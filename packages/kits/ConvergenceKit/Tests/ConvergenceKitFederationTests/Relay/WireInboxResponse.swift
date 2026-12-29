// WireInboxResponse.swift — ConvergenceKitFederationTests
// The fake relay server's side of the wire JSON (spec §1.2): the GET /v1/inbox response.

import Foundation

struct WireInboxResponse: Encodable {
    let envelopes: [WireInboxItem]
    let nextAfter: UInt64?
}
