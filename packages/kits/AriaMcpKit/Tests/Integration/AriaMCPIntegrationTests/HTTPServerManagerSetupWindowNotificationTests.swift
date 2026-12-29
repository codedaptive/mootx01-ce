import Foundation
import Testing
@testable import AriaMCP

@Suite("Manager setup window notifications")
struct HTTPServerManagerSetupWindowNotificationTests {
    private func notificationDoesNotOpen(_ body: String) async throws {
        let harness = try await NotificationRouteHarness.make()
        let response = await harness.call(body, sequence: 1)
        harness.expectEmpty(response, sequence: 1)
        #expect(await harness.opener.calls == 0)
    }

    @Test func noIDNoParamsDoesNotOpen() async throws {
        try await notificationDoesNotOpen(#"{"jsonrpc":"2.0","method":"mootx01/manager/open-setup-window"}"#)
    }

    @Test func noIDEmptyParamsDoesNotOpen() async throws {
        try await notificationDoesNotOpen(#"{"jsonrpc":"2.0","method":"mootx01/manager/open-setup-window","params":{}}"#)
    }

    @Test func nullIDOpens() async throws {
        let harness = try await NotificationRouteHarness.make()
        let response = await harness.call(#"{"jsonrpc":"2.0","id":null,"method":"mootx01/manager/open-setup-window"}"#, sequence: 1)
        try harness.expectJSON(response, sequence: 1, value: .object([
            "jsonrpc": .string("2.0"), "id": .null, "result": .object(["setup_code": .string("setup-code-123")])
        ]))
        #expect(await harness.opener.calls == 1)
    }

    @Test func numericIDOpens() async throws {
        let harness = try await NotificationRouteHarness.make()
        let response = await harness.call(#"{"jsonrpc":"2.0","id":4,"method":"mootx01/manager/open-setup-window"}"#, sequence: 1)
        try harness.expectJSON(response, sequence: 1, value: .object([
            "jsonrpc": .string("2.0"), "id": .integer(4), "result": .object(["setup_code": .string("setup-code-123")])
        ]))
        #expect(await harness.opener.calls == 1)
    }

    @Test func nullIDWithParamsIsInvalid() async throws {
        let harness = try await NotificationRouteHarness.make()
        let response = await harness.call(#"{"jsonrpc":"2.0","id":null,"method":"mootx01/manager/open-setup-window","params":{}}"#, sequence: 1)
        try harness.expectJSON(response, sequence: 1, value: .object([
            "jsonrpc": .string("2.0"), "id": .null,
            "error": .object(["code": .integer(-32602), "message": .string("Invalid manager setup window request")])
        ]))
        #expect(await harness.opener.calls == 0)
    }

    @Test func restrictedSessionNotificationDoesNotOpen() async throws {
        let harness = try await NotificationRouteHarness.make()
        try await harness.restrict()
        let response = await harness.call(#"{"jsonrpc":"2.0","method":"mootx01/manager/open-setup-window"}"#, sequence: 2)
        harness.expectEmpty(response, sequence: 2)
        #expect(await harness.opener.calls == 0)
    }

    @Test func restrictedSessionNotificationWithParamsDoesNotOpen() async throws {
        let harness = try await NotificationRouteHarness.make()
        try await harness.restrict()
        let response = await harness.call(#"{"jsonrpc":"2.0","method":"mootx01/manager/open-setup-window","params":{}}"#, sequence: 2)
        harness.expectEmpty(response, sequence: 2)
        #expect(await harness.opener.calls == 0)
    }
}
