// WireSendBody.swift — ConvergenceKitFederationTests
// The fake relay server's side of the wire JSON (spec §1.2): the POST /v1/send body.

import Foundation

/// The JSON representation of a SignedEnvelope as it arrives in POST /v1/send/{hex}.
/// Matches the spec §1.2 request body.
struct WireSendBody: Decodable {
    let senderPublicKey: Data
    let payloadKind: UInt8
    let payload: Data
    let signature: Data
    let hlc: WireHLC
}
