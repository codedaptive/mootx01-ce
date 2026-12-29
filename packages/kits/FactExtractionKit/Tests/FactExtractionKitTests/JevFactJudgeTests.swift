// JevFactJudgeTests.swift
//
// The Jev judge (JevFactJudge.swift), through a stub transport only: no test
// makes a network call, and the key is a canned fixture string.
//
//   request     — the body is the lab's request, byte for byte (the shared
//                 fixture string the Rust twin checks too), and the claim form.
//   gate        — a private, secret, restricted, non-exportable, vault-class
//                 or unknown-sensitivity source sends nothing and gets the
//                 local verdict; a permitted one sends one request.
//   fallback    — offline, timeout, rate limit, redirect, any other status,
//                 an oversized, malformed or out-of-range answer, and any
//                 other error each give the local verdict, or unjudged with no
//                 local judge.
//   cuts        — the group table.
//   key         — no failure, log line or description carries the key.
//   extractor   — below its group's cut a candidate is not stored; at or
//                 above it is stored with Jev's p(true) and judge source jev,
//                 and the floor does not drop it.
//
// Rust twin: rust-providers/tests/jev_fact_judge_tests.rs.

import Foundation
import Testing
@testable import FactExtractionKit
@testable import FactExtractionKitProviders

/// A canned stand-in for a TypeSafe key.
private let cannedKey = "fixture-jev-key-NOT-REAL-7f3a9c"
private let permitted = FactSourceAccess(sensitivity: 0, exportability: 32, provenanceSensitivity: 0, vaultClass: false)

/// Records every request and answers from a script.
private actor StubTransport: JevTransport {
    enum Reply { case response(Int, Data), failure(any Error) }
    private var replies: [Reply]
    private(set) var requests: [(body: Data, bearer: String)] = []
    init(_ replies: [Reply]) { self.replies = replies }
    func post(body: Data, bearer: String) async throws -> JevHTTPResponse {
        requests.append((body, bearer))
        let reply = replies.isEmpty ? .failure(JevJudgeFailure.offline) : replies.removeFirst()
        switch reply {
        case .response(let status, let data): return JevHTTPResponse(status: status, body: data)
        case .failure(let error): throw error
        }
    }
}

/// Always 0.42, on the device.
private struct FixedLocal: LocalScoringJudge {
    func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double { 0.42 }
}

private final class Lines: @unchecked Sendable {
    private let lock = NSLock()
    private var all: [String] = []
    func add(_ line: String) { lock.withLock { all.append(line) } }
    var lines: [String] { lock.withLock { all } }
}

/// A settable clock.
private final class Clock: @unchecked Sendable {
    private let lock = NSLock()
    private var value: Date
    init(_ seconds: TimeInterval) { value = Date(timeIntervalSince1970: seconds) }
    var now: Date { lock.withLock { value } }
    func advance(_ seconds: TimeInterval) { lock.withLock { value = value.addingTimeInterval(seconds) } }
}

/// A settable key in force.
private final class KeyBox: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: JevKey?
    init(_ key: JevKey?) { stored = key }
    var key: JevKey? {
        get { lock.withLock { stored } }
        set { lock.withLock { stored = newValue } }
    }
}

/// Counts the releases it is asked for.
private actor ReleaseCounting: FactJudge {
    private(set) var releases = 0
    func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment {
        .local(confidence: 0.42)
    }
    func releaseModel() async { releases += 1 }
}

private func answer(_ noul: String) -> Data { Data(#"{"answers":{"stated":{"noul":\#(noul)}}}"#.utf8) }

private let candidate = FactJudgeCandidate(template: "routine", variant: nil,
                                           fields: ["action": "plays chess", "actor": "Maya", "when": ""])

@Suite("Jev judge")
struct JevFactJudgeTests {

    /// The shared request fixture (Rust: `REQUEST_FIXTURE`).
    static let requestFixture = #"{"model":"jev-latest","questions":{"stated":{"criteria":{"false":"the text does not support the fact, a value is wrong or invented, or it does not fit the template meaning","true":"the text states or clearly implies the fact, and the fact fits the template meaning"},"instructions":"Is the fact true according to the text: does the text state or clearly imply it, with every value in the fact supported by the text, and does it match the meaning of its template?","type":"noul"}},"state":{"fact":"routine: action = plays chess; actor = Maya","template meaning":"routine: a habitual or recurring activity of a person","text":"Maya plays chess every \"Sunday\".\nShe/he wins."}}"#

    @Test("the body is the lab's request, byte for byte; the claim lists non-blank fields in name order")
    func requestBody() throws {
        #expect(JevRequest.claim(candidate) == "routine: action = plays chess; actor = Maya")
        let body = try JevRequest.body(candidate: candidate, spanText: "Maya plays chess every \"Sunday\".\nShe/he wins.",
                                       meaning: JevTemplateMeanings.meanings["routine"]!)
        #expect(String(decoding: body, as: UTF8.self) == Self.requestFixture)
        #expect(JevRequest.endpoint.absoluteString == "https://api.typesafe.ai/v1/systemone")
        #expect(JevTemplateMeanings.meanings.count == 38)
        #expect(JevTemplateMeanings.meanings["birthday"] == nil)
    }

    @Test("a source that may not leave the device sends nothing and gets the local verdict")
    func gate() async throws {
        let refused = [
            FactSourceAccess(sensitivity: 0, exportability: 0, provenanceSensitivity: 0, vaultClass: false),    // not exportable (the default)
            FactSourceAccess(sensitivity: 32, exportability: 32, provenanceSensitivity: 0, vaultClass: false),  // private tier
            FactSourceAccess(sensitivity: 48, exportability: 32, provenanceSensitivity: 0, vaultClass: false),  // secret
            FactSourceAccess(sensitivity: 8, exportability: 32, provenanceSensitivity: 0, vaultClass: false),   // between tiers: unknown
            FactSourceAccess(sensitivity: 0, exportability: 32, provenanceSensitivity: 0, vaultClass: true),    // vault-class (operational bit 30)
            FactSourceAccess(sensitivity: 0, exportability: 32, provenanceSensitivity: 48, vaultClass: false),  // captured secret, relabelled
            FactSourceAccess(sensitivity: 0, exportability: 32, provenanceSensitivity: 32, vaultClass: false),  // captured restricted
            FactSourceAccess(sensitivity: 0, exportability: 32, provenanceSensitivity: 8, vaultClass: false),   // capture value between tiers
            .localOnly,
        ]
        for source in refused {
            let stub = StubTransport([.response(200, answer("0.99"))])
            let judge = JevFactJudge(local: FixedLocal(), key: JevKey(cannedKey)!, transport: stub)
            #expect(try await judge.judge(candidate, spanText: "Maya plays chess.", source: source) == .local(confidence: 0.42))
            #expect(await stub.requests.isEmpty, "\(source)")
        }
        #expect(FactSourceAccess(sensitivity: 16, exportability: 32, provenanceSensitivity: 0, vaultClass: false).permitsLeavingDevice)
        let stub = StubTransport([.response(200, answer("0.93"))])
        let judge = JevFactJudge(local: FixedLocal(), key: JevKey(cannedKey)!, transport: stub)
        #expect(try await judge.judge(candidate, spanText: "Maya plays chess.", source: permitted) == .jev(pTrue: 0.93, cut: 0.89))
        let requests = await stub.requests
        #expect(requests.count == 1)
        #expect(requests.first?.bearer == cannedKey)
        // A template without a meaning is not sent.
        let birthday = FactJudgeCandidate(template: "birthday", variant: nil, fields: ["subject": "Maya", "value": "1 May"])
        let quiet = StubTransport([])
        #expect(try await JevFactJudge(local: FixedLocal(), key: JevKey(cannedKey)!, transport: quiet)
            .judge(birthday, spanText: "Maya was born on 1 May.", source: permitted) == .local(confidence: 0.42))
        #expect(await quiet.requests.isEmpty)
    }

    @Test("every failure class falls back to the local judge, or leaves the fact unjudged without one; no line carries the key")
    func fallback() async throws {
        let cases: [(StubTransport.Reply, JevJudgeFailure)] = [
            (.failure(JevJudgeFailure.offline), .offline),
            (.failure(JevJudgeFailure.timeout), .timeout),
            (.response(429, Data()), .rateLimited),
            (.response(302, Data()), .redirect),
            (.response(500, Data("server says \(cannedKey)".utf8)), .status(500)),
            (.response(200, Data(repeating: 0x20, count: JevRequest.maximumResponseBytes + 1)), .oversized),
            (.response(200, Data("not json".utf8)), .malformed),
            (.response(200, answer("1.5")), .malformed),
            (.response(200, answer("true")), .malformed),
            (.response(200, Data(#"{"answers":{}}"#.utf8)), .malformed),
            (.failure(URLError(.badServerResponse)), .transport("URLError")),
        ]
        let lines = Lines()
        for (reply, expected) in cases {
            for local in [FixedLocal() as (any FactJudge)?, nil] {
                let stub = StubTransport([reply])
                let judge = JevFactJudge(local: local, key: JevKey(cannedKey)!, transport: stub,
                                         failureLog: { lines.add($0.description) })
                let verdict = try await judge.judge(candidate, spanText: "Maya plays chess.", source: permitted)
                #expect(verdict == (local == nil ? .unjudged : .local(confidence: 0.42)), "\(expected)")
                #expect(await stub.requests.count == 1)
            }
        }
        #expect(lines.lines.count == cases.count * 2)
        #expect(lines.lines.contains("jev judge: HTTP 500"))
        #expect(lines.lines.contains("jev judge: rate limited"))
        let everything = lines.lines + cases.map { $0.1.description } + [JevKey(cannedKey)!.description,
            String(reflecting: JevKey(cannedKey)!), "\(JevKey(cannedKey)!)"]
        #expect(!everything.contains { $0.contains(cannedKey) })
        #expect(JevKey("   ") == nil)
    }

    @Test("a path failure pauses Jev for a minute and a batch end lifts it; a status does not pause")
    func pause() async throws {
        let clock = Clock(1_000)
        let stub = StubTransport([.failure(JevJudgeFailure.timeout), .response(200, answer("0.9"))])
        let judge = JevFactJudge(local: FixedLocal(), key: JevKey(cannedKey)!, transport: stub, now: { clock.now })
        for _ in 0..<6 {
            #expect(try await judge.judge(candidate, spanText: "x", source: permitted) == .local(confidence: 0.42))
        }
        #expect(await stub.requests.count == 1)
        clock.advance(JevFactJudge.pauseSeconds)
        #expect(try await judge.judge(candidate, spanText: "x", source: permitted) == .jev(pTrue: 0.9, cut: 0.89))
        #expect(await stub.requests.count == 2)

        let second = StubTransport([.response(500, Data()), .failure(JevJudgeFailure.offline), .response(200, answer("0.9"))])
        let other = JevFactJudge(local: FixedLocal(), key: JevKey(cannedKey)!, transport: second, now: { clock.now })
        _ = try await other.judge(candidate, spanText: "x", source: permitted)
        _ = try await other.judge(candidate, spanText: "x", source: permitted)
        _ = try await other.judge(candidate, spanText: "x", source: permitted)
        #expect(await second.requests.count == 2, "paused after offline, not after the status")
        await other.releaseModel()
        #expect(try await other.judge(candidate, spanText: "x", source: permitted) == .jev(pTrue: 0.9, cut: 0.89))
    }

    @Test("a refused key sends nothing more until the estate holds another; no key in force stops requests at once")
    func refusedKeyAndLiveSource() async throws {
        let current = KeyBox(JevKey(cannedKey))
        let stub = StubTransport([.response(401, Data()), .response(200, answer("0.9"))])
        let judge = JevFactJudge(local: FixedLocal(), keySource: { current.key }, transport: stub,
                                 now: { Date(timeIntervalSince1970: 0) })
        for _ in 0..<4 { _ = try await judge.judge(candidate, spanText: "x", source: permitted) }
        await judge.releaseModel()
        _ = try await judge.judge(candidate, spanText: "x", source: permitted)
        #expect(await stub.requests.count == 1, "one request with the refused key")
        current.key = JevKey("fixture-jev-key-NOT-REAL-second")
        #expect(try await judge.judge(candidate, spanText: "x", source: permitted) == .jev(pTrue: 0.9, cut: 0.89))
        current.key = nil
        #expect(try await judge.judge(candidate, spanText: "x", source: permitted) == .local(confidence: 0.42))
        #expect(await stub.requests.count == 2)
        // A 403 refuses the key as a 401 does.
        let forbidden = StubTransport([.response(403, Data()), .response(200, answer("0.9"))])
        let other = JevFactJudge(local: FixedLocal(), key: JevKey(cannedKey)!, transport: forbidden)
        for _ in 0..<3 { _ = try await other.judge(candidate, spanText: "x", source: permitted) }
        #expect(await forbidden.requests.count == 1)
        // dump and mirrors show no key either.
        var dumped = ""
        dump(JevKey(cannedKey)!, to: &dumped)
        #expect(!dumped.contains(cannedKey))
    }

    @Test("a release reaches the local judge, so its model unloads between batches")
    func releaseReachesTheLocalJudge() async throws {
        let local = ReleaseCounting()
        await JevFactJudge(local: local, key: JevKey(cannedKey)!, transport: StubTransport([])).releaseModel()
        #expect(await local.releases == 1)
        // Without a local judge there is nothing to release.
        await JevFactJudge(local: nil, key: JevKey(cannedKey)!, transport: StubTransport([])).releaseModel()
    }

    @Test("the group cuts: actions 0.89, states 0.76, every other template 0.75")
    func cuts() {
        #expect(JevJudgeCuts.group(of: "routine") == .actions && JevJudgeCuts.cut(.actions) == 0.89)
        #expect(JevJudgeCuts.group(of: "item_state") == .states && JevJudgeCuts.cut(.states) == 0.76)
        #expect(JevJudgeCuts.group(of: "age") == .fact && JevJudgeCuts.group(of: "purchase") == .fact)
        #expect(JevJudgeCuts.cut(.fact) == 0.75)
        #expect(JevJudgeCuts.actions.count == 5 && JevJudgeCuts.states.count == 6)
    }

    @Test("below its cut a candidate is not stored; at or above it is stored as Jev's, and the floor keeps it")
    func throughTheExtractor() async throws {
        // The conformance fixture's templates are age and occupation (the fact group, cut 0.75).
        var request = FactJudgeStageConformanceTests.request()
        request.sourceAccess = permitted
        let below = StubTransport(Array(repeating: .response(200, answer("0.5")), count: 8))
        let dropped = try await FactJudgeStageConformanceTests.extractor(
            judge: JevFactJudge(local: FixedLocal(), key: JevKey(cannedKey)!, transport: below)).extractShaped(request)
        #expect(dropped.canonicalCandidates.isEmpty)
        #expect(dropped.rejectedReasons.contains { $0.hasSuffix(":" + SelectedTinyFactExtractor.belowJevCutReason) })
        // The span's below-cut candidates come before its parse refusals, in both ports (the Rust twin
        // asserts the same list).
        #expect(dropped.rejectedReasons == ["age:below_jev_cut", "occupation:below_jev_cut", "age:below_jev_cut",
                                            "age:ungrounded", "age:below_jev_cut"])

        let above = StubTransport(Array(repeating: .response(200, answer("0.8")), count: 8))
        let kept = try await FactJudgeStageConformanceTests.extractor(
            judge: JevFactJudge(local: FixedLocal(), key: JevKey(cannedKey)!, transport: above)).extractShaped(request)
        #expect(!kept.canonicalCandidates.isEmpty)
        #expect(kept.canonicalCandidates.allSatisfy { $0.judgeSource == .jev && $0.candidate.confidence == 0.8 })
        let floored = FactConfidenceFloor.apply(0.99, to: kept)
        #expect(floored.canonicalCandidates.count == kept.canonicalCandidates.count, "a Jev-decided fact passed its cut")
        #expect(floored.response.candidates == kept.response.candidates)

        // The same request from a source that may not leave: the local judge decides, nothing is sent.
        var local = request
        local.sourceAccess = .localOnly
        let silent = StubTransport([])
        let localResult = try await FactJudgeStageConformanceTests.extractor(
            judge: JevFactJudge(local: FixedLocal(), key: JevKey(cannedKey)!, transport: silent)).extractShaped(local)
        #expect(localResult.canonicalCandidates.allSatisfy { $0.judgeSource == .local && $0.candidate.confidence == 0.42 })
        #expect(await silent.requests.isEmpty)
        #expect(FactConfidenceFloor.apply(0.99, to: localResult).canonicalCandidates.isEmpty)
    }

    @Test("a local candidate encodes as before the judge source existed; a Jev one carries it; an absent key reads local")
    func candidateEncoding() async throws {
        let result = try await FactJudgeStageConformanceTests.extractor(judge: FixedLocal())
            .extractShaped(FactJudgeStageConformanceTests.request())
        let local = try #require(result.canonicalCandidates.first)
        #expect(local.judgeSource == .local)
        let encoder = JSONEncoder(); encoder.outputFormatting = [.sortedKeys]
        let localText = String(decoding: try encoder.encode(local), as: UTF8.self)
        #expect(!localText.contains("judgeSource"))
        // The keys a local candidate encodes are exactly the two it had before the field.
        let keys = try #require(try JSONSerialization.jsonObject(with: Data(localText.utf8)) as? [String: Any]).keys
        #expect(Set(keys) == ["candidate", "canonicalValue"])
        #expect(try JSONDecoder().decode(ShapedFactCandidate.self, from: Data(localText.utf8)) == local)
        let jev = ShapedFactCandidate(candidate: local.candidate, canonicalValue: local.canonicalValue, judgeSource: .jev)
        let jevText = String(decoding: try encoder.encode(jev), as: UTF8.self)
        #expect(jevText.contains(#""judgeSource":"jev""#))
        #expect(try JSONDecoder().decode(ShapedFactCandidate.self, from: Data(jevText.utf8)) == jev)
    }
}
