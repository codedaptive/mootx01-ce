// WireInboxItem.swift — ConvergenceKitFederationTests
// The fake relay server's side of the wire JSON (spec §1.2): one GET /v1/inbox item.

import Foundation

/// One item in the inbox response (seqno + envelope fields).
struct WireInboxItem: Encodable {
    let seqno: UInt64
    let senderPublicKey: Data
    let payloadKind: UInt8
    let payload: Data
    let signature: Data
    let hlc: WireHLC
}
