import AriaMCP
import ServingLib
import Foundation
import MootIntentCore
import Testing

// MARK: - Recording caller
//
// Stands in for a host's MootToolCalling conformance. It records every call in
// arrival order and answers each one with the reply it was built with.

private actor RouterRecordingCaller: MootToolCalling {
    struct Call: Sendable, Equatable {
        let name: String
        let arguments: [String: JSONValue]
    }

    private(set) var calls: [Call] = []
    private let response: IntentCallResult

    init(response: IntentCallResult) {
        self.response = response
    }

    func callTool(_ name: String, arguments: [String: JSONValue]) async -> IntentCallResult {
        calls.append(Call(name: name, arguments: arguments))
        return response
    }
}

// MARK: - Helpers

/// Routes one URL through a fresh router and a fresh recording caller, and
/// returns the outcome with every tool call the router made.
private func routeURL(
    _ urlString: String,
    permitting schemes: Set<String> = [],
    replying response: IntentCallResult = IntentCallResult(text: "0 results", isError: false)
) async throws -> (outcome: MootURLRouter.Outcome, calls: [RouterRecordingCaller.Call]) {
    let caller = RouterRecordingCaller(response: response)
    let url = try #require(URL(string: urlString))
    let outcome = await MootURLRouter(permittedCallbackSchemes: schemes).route(url, using: caller)
    return (outcome, await caller.calls)
}

/// The rejection reason when the outcome is `.notHandled`, otherwise nil.
private func rejectionReason(_ outcome: MootURLRouter.Outcome) -> String? {
    if case .notHandled(let reason) = outcome { return reason }
    return nil
}

/// An ARIA v2 search reply carrying the given rows under `data.results`.
private func searchReply(_ rows: [JSONValue]) -> JSONValue {
    .object(["data": .object(["results": .array(rows)])])
}

/// One search row: a memory identifier and its subject.
private func searchRow(id: String, subject: String) -> JSONValue {
    .object(["memory_id": .string(id), "subject": .string(subject)])
}

// MARK: - Suite

@Suite("MootURLRouter recall over x-callback-url")
struct DefectsCoreRouterTests {

    // The read-only URL surface forwards its query items as tool arguments,
    // types them as the search tool declares them, and pins the privacy filter.

    @Test("recall forwards query, wing and limit as typed arguments with the exportable filter")
    func recallForwardsTypedArguments() async throws {
        let (_, calls) = try await routeURL(
            "mootx01://x-callback-url/recall?query=ferry&wing=notes&limit=5")
        let expected: [String: JSONValue] = [
            "query": .string("ferry"),
            "wing": .string("notes"),
            "limit": .integer(5),
            "filter": .string("exportable"),
        ]
        #expect(calls.count == 1, "one search call per recall URL; got \(calls.count)")
        #expect(calls.first?.name == "moot_memory_search")
        #expect(calls.first?.arguments == expected)
    }

    // A query item the search tool does not declare is refused before the
    // substrate is reached, so the caller learns which key was wrong.

    @Test("recall refuses an undeclared query item before any tool call")
    func undeclaredQueryItemRefused() async throws {
        let (outcome, calls) = try await routeURL(
            "mootx01://x-callback-url/recall?query=a&answer=always")
        let reason = try #require(rejectionReason(outcome), "the URL must be rejected; got \(outcome)")
        #expect(reason.contains("answer"), "the rejection names the refused key; got: \(reason)")
        #expect(calls.isEmpty, "a refused URL must not reach the substrate")
    }

    @Test("recall refuses an estate selector before any tool call")
    func estateSelectorRefused() async throws {
        let (outcome, calls) = try await routeURL(
            "mootx01://x-callback-url/recall?query=a&estate_id=00000000-0000-0000-0000-000000000000")
        let reason = try #require(rejectionReason(outcome), "the URL must be rejected; got \(outcome)")
        #expect(reason.contains("estate_id"), "the rejection names the refused key; got: \(reason)")
        #expect(calls.isEmpty, "a refused URL must not reach the substrate")
    }

    // Integer parameters must be well-formed integers; anything else is refused
    // at the router so no malformed value reaches the search tool.

    @Test("recall refuses a non-integer limit before any tool call")
    func nonIntegerLimitRefused() async throws {
        let (outcome, calls) = try await routeURL(
            "mootx01://x-callback-url/recall?query=a&limit=abc")
        #expect(rejectionReason(outcome) != nil, "a non-integer limit must be rejected; got \(outcome)")
        #expect(calls.isEmpty, "a refused URL must not reach the substrate")
    }

    @Test("recall refuses a zero limit before any tool call")
    func zeroLimitRefused() async throws {
        let (outcome, calls) = try await routeURL(
            "mootx01://x-callback-url/recall?query=a&limit=0")
        #expect(rejectionReason(outcome) != nil, "a zero limit must be rejected; got \(outcome)")
        #expect(calls.isEmpty, "a refused URL must not reach the substrate")
    }

    // Over-large limits are clamped rather than refused, so one unauthenticated
    // URL cannot pull an unbounded number of rows.

    @Test("recall clamps a limit above the ceiling of 50 to 50")
    func oversizedLimitClamped() async throws {
        let (_, calls) = try await routeURL("mootx01://x-callback-url/recall?query=a&limit=501")
        #expect(calls.count == 1)
        #expect(calls.first?.arguments["limit"] == .integer(50),
            "a limit above 50 must reach the tool as 50")
    }

    // The privacy filter is fixed by the router. A caller-supplied filter must
    // not replace it, so the request is refused rather than widened or narrowed.

    @Test("recall refuses a caller-supplied filter before any tool call")
    func callerFilterRefused() async throws {
        let (outcome, calls) = try await routeURL(
            "mootx01://x-callback-url/recall?query=a&filter=all")
        let reason = try #require(rejectionReason(outcome), "the URL must be rejected; got \(outcome)")
        #expect(reason.contains("filter"), "the rejection names the refused key; got: \(reason)")
        #expect(calls.isEmpty, "a refused URL must not reach the substrate")
    }

    // Callback parameters are routing metadata. They must never be forwarded
    // to the tool, and a permitted callback scheme earns a return URL.

    @Test("recall keeps callback parameters out of the tool arguments and builds a return URL for a permitted scheme")
    func callbackParametersStayOutOfArguments() async throws {
        let (outcome, calls) = try await routeURL(
            "mootx01://x-callback-url/recall?query=a&x-success=myapp://ok",
            permitting: ["myapp"])
        #expect(calls.count == 1, "one search call per recall URL; got \(calls.count)")
        let argumentKeys = calls.first.map { Array($0.arguments.keys) } ?? []
        let forwardedCallbackKeys = argumentKeys.filter { $0.hasPrefix("x-") }
        #expect(forwardedCallbackKeys.isEmpty,
            "x-callback parameters must not reach the tool; got \(forwardedCallbackKeys)")
        guard case .routed(let returnURL, _, _) = outcome else {
            Issue.record("a recall with a permitted callback must route; got \(outcome)")
            return
        }
        #expect(returnURL != nil, "a permitted callback scheme yields a return URL")
    }

    // The callback text lists the admissible rows as `memory_id · subject`,
    // and a gated row (subject set to the absence marker) never appears in it.

    @Test("the rendered callback lists admissible rows and omits gated rows")
    func renderedCallbackOmitsGatedRows() async throws {
        let reply = IntentCallResult(
            text: "2 results",
            structured: searchReply([
                searchRow(id: "m1", subject: "alpha"),
                searchRow(id: "m2", subject: ResultComposer.noSubjectMarker),
            ]),
            isError: false)
        let (outcome, _) = try await routeURL(
            "mootx01://x-callback-url/recall?query=a&x-success=myapp://ok",
            permitting: ["myapp"],
            replying: reply)
        guard case .routed(let returnURL, let resultText, _) = outcome else {
            Issue.record("a recall with a permitted callback must route; got \(outcome)")
            return
        }
        #expect(resultText == "2 results\nm1 · alpha",
            "the result text lists the admissible row only; got: \(resultText)")
        let callbackItems = URLComponents(url: try #require(returnURL), resolvingAgainstBaseURL: false)?
            .queryItems
        let callbackResult = callbackItems?.first(where: { $0.name == "result" })?.value
        #expect(callbackResult != nil, "the return URL carries a result item")
        #expect(!(callbackResult ?? "").contains("m2"),
            "a gated row must not reach the return URL; got: \(callbackResult ?? "nil")")
    }

    @Test("when every row is gated the callback carries the reply text alone")
    func allGatedRowsLeaveReplyTextAlone() async throws {
        let reply = IntentCallResult(
            text: "2 results",
            structured: searchReply([
                searchRow(id: "m2", subject: ResultComposer.noSubjectMarker),
            ]),
            isError: false)
        let (outcome, _) = try await routeURL(
            "mootx01://x-callback-url/recall?query=a&x-success=myapp://ok",
            permitting: ["myapp"],
            replying: reply)
        guard case .routed(_, let resultText, _) = outcome else {
            Issue.record("a recall with a permitted callback must route; got \(outcome)")
            return
        }
        #expect(resultText == "2 results",
            "with no admissible rows the text is the reply text alone; got: \(resultText)")
    }
}
