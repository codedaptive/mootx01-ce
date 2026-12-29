// A signed first-party request for tests that drive the lane in process.
// Shared by the unit (AriaMCPTests) and integration (AriaMCPIntegrationTests)
// targets.

import Foundation
import AriaMCP
import AriaMCPWire
import ServingLib

/// Build a well-formed signed request on the lane.
public func firstPartySignedRequest(
    sessionIdentifier: [UInt8],
    sessionKey: [UInt8],
    sequence: UInt64,
    body: String = #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
    method: String = "POST",
    target: String = "/mcp/first-party",
    contentType: String = "application/json",
    extraHeaders: [StrictHeaderField] = []
) -> StrictHTTPRequest {
    let data = Data(body.utf8)
    let mac = FirstPartyAuthProtocol.requestMAC(
        sessionKey: sessionKey, sessionIdentifier: sessionIdentifier, sequence: sequence,
        method: method, path: target, contentType: contentType, body: data,
        profile: .mootx01
    )
    var headers = [
        StrictHeaderField(name: "content-type", value: contentType),
        StrictHeaderField(
            name: "authorization",
            value: "\(ServingProfile.mootx01.authorizationScheme) "
                + FirstPartyAuthProtocol.base64URLEncode(sessionIdentifier)
        ),
        StrictHeaderField(
            name: "mootx01-sequence",
            value: FirstPartyAuthProtocol.formatSequenceHeader(sequence)
        ),
        StrictHeaderField(
            name: "mootx01-request-mac",
            value: FirstPartyAuthProtocol.base64URLEncode(mac)
        ),
    ]
    headers.append(contentsOf: extraHeaders)
    return StrictHTTPRequest(method: method, requestTarget: target, headers: headers, body: data)
}
