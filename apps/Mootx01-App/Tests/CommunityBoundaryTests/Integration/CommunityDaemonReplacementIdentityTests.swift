import Foundation
import MootCommunityGateway
import Testing

@Suite("Community daemon replacement identity")
struct CommunityDaemonReplacementIdentityTests {
    @Test(
        "A replacement with a different estate, service, or server is refused and preserves the failed read",
        arguments: ["estate", "service", "server"]
    )
    func mismatchedReplacementReturnsFailedRead(_ mismatch: String) async throws {
        let estateID = try #require(UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA"))
        let identity = EstateIdentity.daemon(
            estate: estateID,
            service: DaemonContract.serviceIdentifier
        )
        let tool = "moot_community_lan_status"
        let failedTransport = RestartingCommunityTransport(failingTool: tool)
        let replacementTransport = RestartingCommunityTransport()
        let connector = SequencedReadyConnectionFixture(
            callers: [
                MootCaller(
                    transport: failedTransport,
                    serverName: DaemonContract.serverName,
                    estateIdentity: identity
                ),
                MootCaller(
                    transport: replacementTransport,
                    serverName: mismatch == "server" ? "other-server" : DaemonContract.serverName,
                    estateIdentity: .daemon(
                        estate: mismatch == "estate"
                            ? (try #require(UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")))
                            : estateID,
                        service: mismatch == "service" ? "other-service" : DaemonContract.serviceIdentifier
                    )
                ),
            ],
            estateID: estateID
        )
        let connection = await CommunityDaemonConnections.recovering(connector).connect()
        #expect(connection.state == .ready(identity))
        let caller = try #require(connection.caller)

        let result = await caller.callToolFull(tool, arguments: [:])

        let failedCall = GatewayResponseDecoder.transportFailure(
            request: try #require(await failedTransport.request(for: tool)),
            error: URLError(.cannotConnectToHost)
        )
        #expect(result.requestJSON == failedCall.requestJSON)
        #expect(result.responseJSON == failedCall.responseJSON)
        #expect(result.text == failedCall.text)
        #expect(result.structured == failedCall.structured)
        #expect(result.isError == failedCall.isError)
        #expect(result.failureDisposition == .transport)
        #expect(await connector.connectCount() == 2)
        #expect(await failedTransport.requestCount(for: tool) == 1)
        #expect(await replacementTransport.requestCount(for: tool) == 0)
        #expect(caller.estateIdentity == identity)
        #expect(caller.serverName == DaemonContract.serverName)
    }
}
