import Foundation
import Testing
import LoopbackHTTP
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

@Suite("Restrict recall notifications")
struct HTTPServerRestrictRecallNotificationTests {
    private func notificationDoesNotRestrict(_ body: String) async throws {
        let harness = try await NotificationRouteHarness.make()
        let response = await harness.call(body, sequence: 1)
        harness.expectEmpty(response, sequence: 1)
        let followup = await harness.call(#"{"jsonrpc":"2.0","id":2,"method":"mootx01/manager/open-setup-window"}"#, sequence: 2)
        try harness.expectJSON(followup, sequence: 2, value: .object([
            "jsonrpc": .string("2.0"), "id": .integer(2), "result": .object(["setup_code": .string("setup-code-123")])
        ]))
        #expect(await harness.opener.calls == 1)
    }

    @Test func noIDNoParamsDoesNotRestrict() async throws {
        try await notificationDoesNotRestrict(#"{"jsonrpc":"2.0","method":"mootx01/session/restrict-recall-to-exportable"}"#)
    }

    @Test func noIDEmptyParamsDoesNotRestrict() async throws {
        try await notificationDoesNotRestrict(#"{"jsonrpc":"2.0","method":"mootx01/session/restrict-recall-to-exportable","params":{}}"#)
    }

    @Test func nullIDRestricts() async throws {
        let harness = try await NotificationRouteHarness.make()
        let response = await harness.call(#"{"jsonrpc":"2.0","id":null,"method":"mootx01/session/restrict-recall-to-exportable"}"#, sequence: 1)
        try harness.expectJSON(response, sequence: 1, value: .object([
            "jsonrpc": .string("2.0"), "id": .null, "result": .object(["restricted": .bool(true)])
        ]))
    }

    @Test func numericIDRestricts() async throws {
        let harness = try await NotificationRouteHarness.make()
        let response = await harness.call(#"{"jsonrpc":"2.0","id":7,"method":"mootx01/session/restrict-recall-to-exportable"}"#, sequence: 1)
        try harness.expectJSON(response, sequence: 1, value: .object([
            "jsonrpc": .string("2.0"), "id": .integer(7), "result": .object(["restricted": .bool(true)])
        ]))
    }

    @Test func nullIDWithParamsIsInvalid() async throws {
        let harness = try await NotificationRouteHarness.make()
        let response = await harness.call(#"{"jsonrpc":"2.0","id":null,"method":"mootx01/session/restrict-recall-to-exportable","params":{}}"#, sequence: 1)
        try harness.expectJSON(response, sequence: 1, value: .object([
            "jsonrpc": .string("2.0"), "id": .null,
            "error": .object(["code": .integer(-32602), "message": .string("Invalid session restriction request")])
        ]))
    }

    @Test func restrictedSessionNotificationIsEmpty() async throws {
        let harness = try await NotificationRouteHarness.make()
        try await harness.restrict()
        let response = await harness.call(#"{"jsonrpc":"2.0","method":"mootx01/session/restrict-recall-to-exportable"}"#, sequence: 2)
        harness.expectEmpty(response, sequence: 2)
    }

    @Test func restrictedSessionNotificationWithParamsStaysRestricted() async throws {
        let harness = try await NotificationRouteHarness.make()
        try await harness.restrict()
        let response = await harness.call(#"{"jsonrpc":"2.0","method":"mootx01/session/restrict-recall-to-exportable","params":{}}"#, sequence: 2)
        harness.expectEmpty(response, sequence: 2)
        let followup = await harness.call(#"{"jsonrpc":"2.0","id":3,"method":"mootx01/manager/open-setup-window"}"#, sequence: 3)
        harness.expectSealed(followup, sequence: 3, status: 200, contentType: "application/json", body: followup.body)
        let object = try #require(JSONValue.parse(followup.body).objectValue)
        #expect(object["id"] == .integer(3))
        let error = try #require(object["error"]?.objectValue)
        #expect(error["code"] == .integer(-32601))
        #expect(await harness.opener.calls == 0)
    }
}
