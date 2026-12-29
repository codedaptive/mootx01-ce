import ServingLib
import Foundation
import MootIntentCore
import Testing

// MARK: - Transport failures, substrate refusals, and answered calls
//
// An error result says where it came from. A substrate refusal means the
// substrate or the ARIA surface answered and declined the operation. A
// transport failure means no answer arrived: the connection was lost, the call
// timed out, or the outcome is unknown. A not-sent failure is a transport failure
// that provably never left the app: nothing was sent, so no outcome is unknown.
// A person reads all three differently, so the core keeps them apart from the
// moment a result is built until the caller sees a thrown error or an empty
// answer.
//
// Each test builds the one result it needs, so the error a test expects follows
// from that result alone.

// MARK: - Stub caller

/// Answers every tool call with one fixed result and records each call it receives.
private actor TransportStubCaller: MootToolCalling {
    struct Call: Sendable {
        let name: String
        let arguments: [String: JSONValue]
    }

    private(set) var calls: [Call] = []
    private let reply: IntentCallResult

    init(reply: IntentCallResult) {
        self.reply = reply
    }

    func callTool(_ name: String, arguments: [String: JSONValue]) async -> IntentCallResult {
        calls.append(Call(name: name, arguments: arguments))
        return reply
    }
}

// MARK: - Helpers

/// What a throwing call produced, reduced to a value the tests can compare.
private enum ReportedThrow: Equatable, CustomStringConvertible {
    /// The call returned normally.
    case nothing
    /// `IntentToolError.substrateRefused`, with its payload.
    case refused(String)
    /// `IntentToolError.transportFailed`, with its payload.
    case transportFailed(String)
    /// `IntentToolError.notSent`, with its payload.
    case notSent(String)
    /// Any other error, named by its description.
    case other(String)

    var description: String {
        switch self {
        case .nothing:
            return "nothing"
        case .refused(let why):
            return "refused(\(why))"
        case .transportFailed(let why):
            return "transportFailed(\(why))"
        case .notSent(let why):
            return "notSent(\(why))"
        case .other(let what):
            return "other(\(what))"
        }
    }
}

/// Runs `body` and reports what it threw, or `.nothing` when it returned normally.
private func reportedThrow(_ body: () async throws -> Void) async -> ReportedThrow {
    do {
        try await body()
        return .nothing
    } catch let error as IntentToolError {
        switch error {
        case .substrateRefused(let why):
            return .refused(why)
        case .transportFailed(let why):
            return .transportFailed(why)
        case .notSent(let why):
            return .notSent(why)
        }
    } catch {
        return .other(String(describing: error))
    }
}

/// An ARIA v2 search reply carrying the given rows under `data.results`.
private func searchReply(_ rows: [JSONValue]) -> JSONValue {
    .object(["data": .object(["results": .array(rows)])])
}

/// One search row: a memory identifier and its subject.
private func searchRow(id: String, subject: String) -> JSONValue {
    .object(["memory_id": .string(id), "subject": .string(subject)])
}

// MARK: - IntentCallResult: origin and throwing

@Suite("Transport failure: a result carries its origin and throws its own error")
struct TransportFailureResultTests {

    @Test("a result that is not an error defaults to substrate origin and does not throw")
    func successfulResultDoesNotThrow() async {
        let result = IntentCallResult(text: "t", isError: false)

        #expect(result.failureOrigin == .substrate, "the origin defaults to substrate")
        let thrownError = await reportedThrow { try result.throwIfFailed() }
        #expect(thrownError == .nothing)
    }

    @Test("a plain error result is a refusal: it throws the refusal and is not a transport failure")
    func plainErrorResultIsARefusal() async {
        let result = IntentCallResult(text: "no", isError: true)

        #expect(result.failureOrigin == .substrate)
        #expect(result.isRefusal)
        #expect(!result.isTransportFailure)
        let thrownError = await reportedThrow { try result.throwIfFailed() }
        #expect(thrownError == .refused("no"))
    }

    @Test("the transport factory builds an error result marked transport, which throws the transport error")
    func transportFactoryIsATransportFailure() async {
        let result = IntentCallResult.transportFailure("lost")

        #expect(result.isError)
        #expect(result.failureOrigin == .transport)
        #expect(result.isTransportFailure)
        #expect(!result.isRefusal)
        let thrownError = await reportedThrow { try result.throwIfFailed() }
        #expect(thrownError == .transportFailed("lost"))
    }

    @Test("an error result built with transport origin matches the factory")
    func explicitTransportOriginMatchesTheFactory() async {
        let explicit = IntentCallResult(text: "x", isError: true, failureOrigin: .transport)
        let factory = IntentCallResult.transportFailure("x")

        #expect(explicit.text == factory.text)
        #expect(explicit.failureOrigin == factory.failureOrigin)
        #expect(explicit.isTransportFailure)
        #expect(!explicit.isRefusal)
        let thrownError = await reportedThrow { try explicit.throwIfFailed() }
        #expect(thrownError == .transportFailed("x"))
    }

    @Test("the origin is read only when the result is an error: a success marked transport is neither failure")
    func originIsIgnoredOnSuccess() async {
        let result = IntentCallResult(text: "ok", isError: false, failureOrigin: .transport)

        #expect(!result.isTransportFailure, "isTransportFailure requires isError")
        #expect(!result.isRefusal, "isRefusal requires isError")
        let thrownError = await reportedThrow { try result.throwIfFailed() }
        #expect(thrownError == .nothing)
    }

    @Test("the not-sent factory builds an error result marked notSent: it throws the not-sent error and still reads as a transport failure")
    func notSentFactoryNeverLeftTheApp() async {
        let result = IntentCallResult.notSent("never sent")

        #expect(result.isError)
        #expect(result.failureOrigin == .notSent)
        #expect(result.isNotSent)
        #expect(!result.isRefusal)
        #expect(result.isTransportFailure, "a not-sent call still reads as a transport failure for the consumers that read that predicate")
        let thrownError = await reportedThrow { try result.throwIfFailed() }
        #expect(thrownError == .notSent("never sent"))
    }

    @Test("an error result built with notSent origin matches the factory")
    func explicitNotSentOriginMatchesTheFactory() async {
        let explicit = IntentCallResult(text: "x", isError: true, failureOrigin: .notSent)
        let factory = IntentCallResult.notSent("x")

        #expect(explicit.text == factory.text)
        #expect(explicit.failureOrigin == factory.failureOrigin)
        #expect(explicit.isNotSent)
        let thrownError = await reportedThrow { try explicit.throwIfFailed() }
        #expect(thrownError == .notSent("x"))
    }

    @Test("the transport factory is outcome-unknown, not not-sent, so it never claims the call did not leave")
    func transportFactoryIsNotNotSent() {
        let result = IntentCallResult.transportFailure("lost")

        #expect(result.failureOrigin != .notSent)
        #expect(!result.isNotSent)
    }

    @Test("a success marked notSent is neither failure and does not throw")
    func notSentOriginIsIgnoredOnSuccess() async {
        let result = IntentCallResult(text: "ok", isError: false, failureOrigin: .notSent)

        #expect(!result.isNotSent, "isNotSent requires isError")
        #expect(!result.isTransportFailure, "isTransportFailure requires isError")
        let thrownError = await reportedThrow { try result.throwIfFailed() }
        #expect(thrownError == .nothing)
    }
}

// MARK: - CaptureSink: a throwing site reports the origin it was given

@Suite("Transport failure: CaptureSink reports the origin of the failed call")
struct TransportCaptureSinkTests {

    @Test("a capture whose call is lost throws the transport error, not the refusal")
    func captureReportsTransportFailureAsTransportFailed() async {
        let caller = TransportStubCaller(reply: .transportFailure("lost"))

        let thrownError = await reportedThrow {
            _ = try await CaptureSink().capture(.init(text: "a shared note"), using: caller)
        }

        #expect(thrownError == .transportFailed("lost"))
        #expect(await caller.calls.count == 1, "the capture reached the caller once")
    }

    @Test("a capture whose call never left the app throws the not-sent error")
    func captureReportsNotSentAsNotSent() async {
        let caller = TransportStubCaller(reply: .notSent("never sent"))

        let thrownError = await reportedThrow {
            _ = try await CaptureSink().capture(.init(text: "a shared note"), using: caller)
        }

        #expect(thrownError == .notSent("never sent"))
        #expect(await caller.calls.count == 1, "the capture reached the caller once")
    }

    @Test("a capture the substrate refuses throws the refusal")
    func captureReportsPlainErrorAsRefusal() async {
        let caller = TransportStubCaller(reply: IntentCallResult(text: "no", isError: true))

        let thrownError = await reportedThrow {
            _ = try await CaptureSink().capture(.init(text: "a shared note"), using: caller)
        }

        #expect(thrownError == .refused("no"))
    }

    @Test("a capture that is answered returns the filed text")
    func successfulCaptureReturnsFiledText() async throws {
        let caller = TransportStubCaller(reply: IntentCallResult(text: "filed memory 1", isError: false))

        let text = try await CaptureSink().capture(.init(text: "a shared note"), using: caller)

        #expect(text == "filed memory 1")
    }
}

// MARK: - HeavyVerbCore: answered calls and failure origins

@Suite("Heavy verbs return answered calls and report the origin of failed calls")
struct TransportHeavyVerbTests {

    @Test("an answered reindex returns the acknowledgement from its single argument-free call")
    func pinExistingReindexAcknowledgement() async throws {
        let caller = TransportStubCaller(reply: IntentCallResult(text: "reindex accepted", isError: false))

        let text = try await HeavyVerbCore.startReindex(caller: caller)

        #expect(text == "reindex accepted")
        #expect(!text.isEmpty)
        let calls = await caller.calls
        #expect(calls.count == 1)
        #expect(calls.map(\.name) == ["moot_reindex"])
        #expect(calls.allSatisfy { $0.arguments.isEmpty })
    }

    @Test("dream on a lost connection throws the transport error")
    func dreamReportsTransportFailureAsTransportFailed() async {
        let caller = TransportStubCaller(reply: .transportFailure("lost"))

        let thrownError = await reportedThrow { _ = try await HeavyVerbCore.dream(caller: caller) }

        #expect(thrownError == .transportFailed("lost"))
    }

    @Test("dream on a call that never left the app throws the not-sent error")
    func dreamReportsNotSentAsNotSent() async {
        let caller = TransportStubCaller(reply: .notSent("never sent"))

        let thrownError = await reportedThrow { _ = try await HeavyVerbCore.dream(caller: caller) }

        #expect(thrownError == .notSent("never sent"))
    }

    @Test("dream the substrate refuses throws the refusal")
    func dreamReportsPlainErrorAsRefusal() async {
        let caller = TransportStubCaller(reply: IntentCallResult(text: "no", isError: true))

        let thrownError = await reportedThrow { _ = try await HeavyVerbCore.dream(caller: caller) }

        #expect(thrownError == .refused("no"))
    }

    @Test("reindex on a lost connection throws the transport error")
    func reindexReportsTransportFailureAsTransportFailed() async {
        let caller = TransportStubCaller(reply: .transportFailure("lost"))

        let thrownError = await reportedThrow { _ = try await HeavyVerbCore.startReindex(caller: caller) }

        #expect(thrownError == .transportFailed("lost"))
    }
}

// MARK: - Recall: the two entry points answer a transport failure differently

@Suite("Transport failure: recall answers empty on a refusal and keeps a transport failure visible")
struct TransportRecallTests {

    @Test("recallDrawers answers empty when the call is lost")
    func recallDrawersAnswersEmptyOnTransportFailure() async {
        let caller = TransportStubCaller(reply: .transportFailure("lost"))

        let rows = await caller.recallDrawers(query: "ferry")

        #expect(rows.isEmpty)
    }

    @Test("recallDrawers answers empty when the call never left the app")
    func recallDrawersAnswersEmptyOnNotSent() async {
        let caller = TransportStubCaller(reply: .notSent("never sent"))

        let rows = await caller.recallDrawers(query: "ferry")

        #expect(rows.isEmpty)
    }

    @Test("recallDrawersThrowingTransport keeps a not-sent call as a transport failure, not the not-sent error")
    func throwingRecallKeepsNotSentAsTransportFailed() async {
        let caller = TransportStubCaller(reply: .notSent("never sent"))

        let thrownError = await reportedThrow {
            _ = try await caller.recallDrawersThrowingTransport(query: "ferry")
        }

        #expect(thrownError == .transportFailed("never sent"))
    }

    @Test("recallDrawers answers empty when the substrate refuses")
    func recallDrawersAnswersEmptyOnRefusal() async {
        let caller = TransportStubCaller(reply: IntentCallResult(text: "no", isError: true))

        let rows = await caller.recallDrawers(query: "ferry")

        #expect(rows.isEmpty)
    }

    @Test("recallDrawersThrowingTransport throws the transport error when the call is lost")
    func throwingRecallThrowsOnTransportFailure() async {
        let caller = TransportStubCaller(reply: .transportFailure("lost"))

        let thrownError = await reportedThrow {
            _ = try await caller.recallDrawersThrowingTransport(query: "ferry")
        }

        #expect(thrownError == .transportFailed("lost"))
    }

    @Test("recallDrawersThrowingTransport answers empty when the substrate refuses")
    func throwingRecallAnswersEmptyOnRefusal() async throws {
        let caller = TransportStubCaller(reply: IntentCallResult(text: "no", isError: true))

        let rows = try await caller.recallDrawersThrowingTransport(query: "ferry")

        #expect(rows.isEmpty)
    }

    @Test("recallDrawersThrowingTransport makes the same call and decodes the same rows as recallDrawers")
    func throwingRecallMatchesRecallDrawersOnSuccess() async throws {
        let rows = searchReply([
            searchRow(id: "m1", subject: "alpha"),
            searchRow(id: "m2", subject: "beta"),
        ])
        let caller = TransportStubCaller(reply: IntentCallResult(text: "2 results", structured: rows, isError: false))

        let throwing = try await caller.recallDrawersThrowingTransport(query: "ferry", limit: 5)
        let plain = await caller.recallDrawers(query: "ferry", limit: 5)

        #expect(throwing == plain)
        #expect(throwing.map { $0.id } == ["m1", "m2"])
        let calls = await caller.calls
        #expect(calls.count == 2, "each entry point makes one call")
        #expect(calls.allSatisfy { $0.name == "moot_memory_search" })
        #expect(calls[0].arguments == calls[1].arguments)
        #expect(calls[0].arguments == ["query": .string("ferry"), "limit": .integer(5)])
    }

    @Test("a blank query takes the listing path, and a transport failure there throws too")
    func blankQueryListingThrowsOnTransportFailure() async {
        let caller = TransportStubCaller(reply: .transportFailure("lost"))

        let thrownError = await reportedThrow {
            _ = try await caller.recallDrawersThrowingTransport(query: "   ")
        }

        #expect(thrownError == .transportFailed("lost"))
        let names = await caller.calls.map { $0.name }
        #expect(names == ["moot_memory_list"])
    }
}

// MARK: - MootURLRouter: a transport failure takes the error callback

@Suite("Transport failure: the x-callback router sends a lost call to the error callback")
struct TransportRouterTests {

    /// Routes one recall URL that names both callbacks, with the host's
    /// `myapp` scheme permitted, and returns the outcome.
    private func routeRecall(replying reply: IntentCallResult) async throws -> MootURLRouter.Outcome {
        let caller = TransportStubCaller(reply: reply)
        let url = try #require(URL(
            string: "mootx01://x-callback-url/recall?query=ferry&x-success=myapp://ok&x-error=myapp://err"))
        return await MootURLRouter(permittedCallbackSchemes: ["myapp"]).route(url, using: caller)
    }

    @Test("a lost recall routes to the error callback and never to the success callback")
    func transportFailureRoutesToErrorCallback() async throws {
        let outcome = try await routeRecall(replying: .transportFailure("lost"))

        guard case .routed(let returnURL, let resultText, let isError) = outcome else {
            Issue.record("a recall with permitted callbacks must route; got \(outcome)")
            return
        }
        #expect(isError)
        #expect(resultText == "lost")
        #expect(returnURL?.host == "err", "the error callback receives the lost call; got \(String(describing: returnURL))")
        #expect(returnURL?.host != "ok", "the success callback must never receive a lost call")
    }

    @Test("a recall whose call never left the app routes to the error callback and never to the success callback")
    func notSentRoutesToErrorCallback() async throws {
        let outcome = try await routeRecall(replying: .notSent("never sent"))

        guard case .routed(let returnURL, let resultText, let isError) = outcome else {
            Issue.record("a recall with permitted callbacks must route; got \(outcome)")
            return
        }
        #expect(isError)
        #expect(resultText == "never sent")
        #expect(returnURL?.host == "err")
        #expect(returnURL?.host != "ok", "the success callback must never receive a call that never left")
    }

    @Test("a refused recall routes to the error callback, the same as a lost one")
    func refusalRoutesToErrorCallback() async throws {
        let outcome = try await routeRecall(replying: IntentCallResult(text: "no", isError: true))

        guard case .routed(let returnURL, _, let isError) = outcome else {
            Issue.record("a recall with permitted callbacks must route; got \(outcome)")
            return
        }
        #expect(isError)
        #expect(returnURL?.host == "err")
    }

    @Test("an answered recall routes to the success callback")
    func successRoutesToSuccessCallback() async throws {
        let outcome = try await routeRecall(replying: IntentCallResult(text: "0 results", isError: false))

        guard case .routed(let returnURL, _, let isError) = outcome else {
            Issue.record("a recall with permitted callbacks must route; got \(outcome)")
            return
        }
        #expect(!isError)
        #expect(returnURL?.host == "ok")
    }
}

// MARK: - IntentToolError: the transport wording

@Suite("Transport failure: the error's wording names the lost connection")
struct TransportErrorWordingTests {

    @Test("the transport error reads as unreachable, not as a refusal, and the refusal wording is unchanged")
    func transportFailureWordingIsDistinct() {
        let transport = String(localized: IntentToolError.transportFailed("lost").localizedStringResource)
        let refusal = String(localized: IntentToolError.substrateRefused("lost").localizedStringResource)

        #expect(transport == "The MOOT could not be reached: lost")
        #expect(refusal == "The MOOT refused the operation: lost")
        #expect(transport != refusal)
        #expect(!transport.localizedCaseInsensitiveContains("refused"),
            "a lost connection must not read as a refusal; got: \(transport)")
    }

    @Test("the not-sent error says the MOOT was not reached and nothing was sent, distinct from the transport and refusal wording")
    func notSentWordingSaysNothingWasSent() {
        let notSent = String(localized: IntentToolError.notSent("lost").localizedStringResource)
        let transport = String(localized: IntentToolError.transportFailed("lost").localizedStringResource)

        #expect(notSent == "The MOOT could not be reached, so nothing was sent: lost")
        #expect(notSent != transport)
        #expect(!notSent.localizedCaseInsensitiveContains("refused"),
            "a not-sent call must not read as a refusal; got: \(notSent)")
    }
}
