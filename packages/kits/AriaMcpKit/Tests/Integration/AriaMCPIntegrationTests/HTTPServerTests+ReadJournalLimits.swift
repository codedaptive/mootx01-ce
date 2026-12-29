// HTTPServerTests: moot_read_journal's row-count argument over HTTP: v1's `last_n` is
// refused as an unknown key, and a `limit` above the ceiling is clamped.

import Testing
import Foundation
@testable import AriaMCP

extension HTTPServerTests {

    // MARK: - last_n refused, over-ceiling limit clamped in moot_read_journal

    /// last_n=-1 must return invalidParams: `last_n` is v1's name, which the strict
    /// decoder refuses as an unknown key before it reads the value. A `limit` below 1
    /// is refused too, so no value reaches SQLite as LIMIT -1 (a full table scan).
    @Test func readJournalNegativeLastNReturnsInvalidParams() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let body = #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_read_journal","arguments":{"last_n":-1}}}"#
        let result = try #require(httpRequest(port: port, method: "POST", body: body))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        // JSON-RPC error object: code -32602 (invalid params).
        let error = try #require(json["error"] as? [String: Any],
                                 "last_n=-1 must yield a JSON-RPC error; got result instead")
        #expect((error["code"] as? Int) == -32602, "expected invalidParams (-32602); got \(error["code"] ?? "nil")")
    }

    /// last_n=0 must also return invalidParams, again as an unknown key; a `limit`
    /// of 0 is refused as below 1. The Rust port sends the same zero case.
    @Test func readJournalZeroLastNReturnsInvalidParams() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let body = #"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_read_journal","arguments":{"last_n":0}}}"#
        let result = try #require(httpRequest(port: port, method: "POST", body: body))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        let error = try #require(json["error"] as? [String: Any],
                                 "last_n=0 must yield a JSON-RPC error")
        #expect((error["code"] as? Int) == -32602)
    }

    /// `limit` above the ceiling (500) is clamped silently to 500: no error, just
    /// truncated, so a caller asking for 10_000 gets 500 instead of nothing.
    @Test
    func readJournalOverCeilingLimitIsClampedSilently() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let body = #"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"moot_read_journal","arguments":{"limit":1000}}}"#
        let result = try #require(httpRequest(port: port, method: "POST", body: body))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        #expect(json["result"] != nil,
                "limit=1000 must clamp silently to the ceiling, not refuse; got: \(json)")
    }
}
