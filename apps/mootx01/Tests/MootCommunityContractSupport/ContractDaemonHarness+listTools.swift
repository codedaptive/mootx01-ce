import Foundation
import AriaMCP
import MootDaemonProvider
import ServingLib

extension ContractDaemonHarness {

    func listTools(session: inout AuthenticatedSession) throws -> [String] {
        let seq = session.nextSequence()
        let requestID = Int.random(in: 1...Int.max)

        let rpcBody: [String: Any] = [
            "jsonrpc": "2.0",
            "id": requestID,
            "method": "tools/list",
            "params": [:] as [String: Any],
        ]
        let bodyData = try JSONSerialization.data(withJSONObject: rpcBody, options: [.sortedKeys])

        let reqMAC = FirstPartyAuthProtocol.requestMAC(
            sessionKey: session.sessionKey,
            sessionIdentifier: session.sessionIdentifier,
            sequence: seq,
            method: "POST",
            path: session.requestPath,
            contentType: FirstPartyAuthProtocol.contentType,
            body: bodyData,
            profile: .mootx01
        )

        let targetURL = URL(string: session.origin + session.requestPath)!
        var request = URLRequest(url: targetURL)
        request.httpMethod = "POST"
        request.httpBody = bodyData
        request.setValue(FirstPartyAuthProtocol.contentType, forHTTPHeaderField: "content-type")
        request.setValue(
            "\(ServingProfile.mootx01.authorizationScheme) \(FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier))",
            forHTTPHeaderField: FirstPartyAuthProtocol.authorizationHeader
        )
        request.setValue(
            FirstPartyAuthProtocol.formatSequenceHeader(seq),
            forHTTPHeaderField: ServingProfile.mootx01.sequenceHeaderWireName
        )
        request.setValue(
            FirstPartyAuthProtocol.base64URLEncode(reqMAC),
            forHTTPHeaderField: ServingProfile.mootx01.requestMACHeaderWireName
        )

        let httpResp = try syncHTTPRequest(request)
        guard httpResp.status == 200 else {
            throw HarnessError.callFailed(httpResp.status, String(decoding: httpResp.body, as: UTF8.self))
        }

        if let respMACRaw = httpResp.headers[ServingProfile.mootx01.responseMACHeader.lowercased()],
           let respMAC = FirstPartyAuthProtocol.base64URLDecode(respMACRaw) {
            let expected = FirstPartyAuthProtocol.responseMAC(
                sessionKey: session.sessionKey,
                sessionIdentifier: session.sessionIdentifier,
                sequence: seq,
                status: 200,
                contentType: FirstPartyAuthProtocol.contentType,
                body: httpResp.body,
                profile: .mootx01
            )
            guard FirstPartyAuthProtocol.constantTimeEquals(expected, respMAC) else {
                throw HarnessError.badResponseMAC
            }
        }

        guard let rpcResp = try? JSONSerialization.jsonObject(with: httpResp.body) as? [String: Any],
              let result = rpcResp["result"] as? [String: Any],
              let tools = result["tools"] as? [[String: Any]]
        else { throw HarnessError.invalidResponseJSON }

        return tools.compactMap { $0["name"] as? String }
    }

}
