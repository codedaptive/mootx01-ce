#if os(macOS)
import Foundation
import ServingLib
import Testing
@testable import mootx01

@Suite struct URLSessionFrameTransportTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let endpoint: String
        let status: Int?
        var testDescription: String { endpoint }
    }

    @Test(arguments: [
        Row(endpoint: "http://127.0.0.1:4242/status/200", status: 200),
        Row(endpoint: "http://127.0.0.1:4242/status/503", status: 503),
        Row(endpoint: "http://127.0.0.1:4242/plain", status: nil),
    ])
    func postMapsTheReply(row: Row) async throws {
        let endpoint = try #require(URL(string: row.endpoint))
        let transport = URLSessionFrameTransport(session: EchoURLProtocol.session())
        let reply = try await transport.post(Data(#"{"id":7}"#.utf8), to: endpoint)
        #expect(reply == ServingHTTPReply(status: row.status, body: Data("POST\napplication/json\n{\"id\":7}".utf8)))
    }
}

#endif
