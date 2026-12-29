// CommunityResidentHostedEstatesReplyParsing.swift
//
// The decoded hosted-estates shapes and the readers for status, body, JSON, listing,
// response MAC and the shape fixture's entry keys.
// Shared by the CommunityResidentHostedEstatesTests files.

#if canImport(Security)
import Testing
import Foundation
#if canImport(Darwin)
import Darwin
#endif
import GeniusLocusKit
import AriaResident
import MootDaemonProvider
@testable import AriaMCP
@testable import MootCommunityDaemon
import ServingLib

// MARK: - Decoded shapes

/// One hosted-estates entry as both listings write it. `Decodable` ignores extra
/// keys, so the exact key set is checked separately against the shape fixture.
struct HostedRow: Decodable, Equatable {
    let estateUUID: String
    let estateName: String
    let kind: String
    let backend: String
    let mountState: String
    let dutyState: String
}

/// The `{"hosted": [...]}` shape. The first-party `result` and the admin body share it.
struct HostedListing: Decodable, Equatable {
    let hosted: [HostedRow]
}

// MARK: - Reply parsing

/// The status code on a reply's status line. Nil when there is no reply.
func statusCode(_ reply: String?) -> Int? {
    guard let line = reply?.components(separatedBy: "\r\n").first else { return nil }
    let parts = line.split(separator: " ")
    guard parts.count >= 2 else { return nil }
    return Int(parts[1])
}

/// The body of a reply: everything after the header block.
func replyBody(_ reply: String?) -> String {
    reply?.components(separatedBy: "\r\n\r\n").dropFirst().joined(separator: "\r\n\r\n") ?? ""
}

/// A JSON object from text, nil when the text is not one. Records no issue, so the
/// settled-read loop can call it on replies it may retry.
func jsonObject(_ text: String) -> [String: Any]? {
    (try? JSONSerialization.jsonObject(with: Data(text.utf8))) as? [String: Any]
}

/// The `result` object of a hosted-estates reply, nil when the reply has none.
func hostedResultObject(_ reply: String?) -> [String: Any]? {
    jsonObject(replyBody(reply))?["result"] as? [String: Any]
}

/// A listing decoded from a JSON object of the shared shape, nil when it does not decode.
func listing(from object: [String: Any]) -> HostedListing? {
    guard let data = try? JSONSerialization.data(withJSONObject: object) else { return nil }
    return try? JSONDecoder().decode(HostedListing.self, from: data)
}

func expectSealed(_ reply: String?, session: HostedSession, sequence: UInt64) {
    #expect(statusCode(reply) == 200, "the authenticated listing must be answered 200")
    let expected = FirstPartyAuthProtocol.responseMAC(
        sessionKey: session.sessionKey,
        sessionIdentifier: session.sessionIdentifier,
        sequence: sequence,
        status: 200,
        contentType: FirstPartyAuthProtocol.contentType,
        body: Data(replyBody(reply).utf8),
        profile: .mootx01
    )
    #expect(reply?.contains(FirstPartyAuthProtocol.base64URLEncode(expected)) == true,
            "the response MAC must verify over the exact transmitted body")
}

/// The fixture's entry keys: the exact key set every admin listing entry carries.
/// Read from the AriaMcpKit conformance fixture, located from this file's path.
func shapeFixtureEntryKeys() throws -> Set<String> {
    let repositoryRoot = URL(filePath: #filePath)
        .deletingLastPathComponent()  // MootCommunityDaemonIntegrationTests/
        .deletingLastPathComponent()  // Integration/
        .deletingLastPathComponent()  // Tests/
        .deletingLastPathComponent()  // mootx01/
        .deletingLastPathComponent()  // apps/
        .deletingLastPathComponent()  // repository root
    let url = repositoryRoot.appendingPathComponent(
        "packages/kits/AriaMcpKit/Tests/Conformance/aria_admin_estates_shape.json")
    let data = try Data(contentsOf: url)
    let shape = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
    return Set(try #require(shape["entryKeys"] as? [String]))
}
#endif
