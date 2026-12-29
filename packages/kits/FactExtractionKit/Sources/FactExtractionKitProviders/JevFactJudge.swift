// JevFactJudge.swift — FactExtractionKitProviders
//
// The optional cloud fact judge:
// TypeSafe's `jev-latest` asked one noul per candidate fact. When the estate
// turns it on it decides in place of the on-device judge, because it separates
// true facts from false ones far better; FACTEXTRACTIONKIT_SPEC.md records the
// evaluation behind that.
//
// Off by default. It runs only when the estate's preferences hold a key and
// the switch is on (`fact_judge_jev.key`, `fact_judge_jev.switch`); the host
// wraps the local judge in it, and the judge reads the key in force before
// each request (`keySource`), so turning the switch off or clearing the key
// stops requests in a running server. For each candidate, in this order:
//
// 1. The sensitivity gate runs before anything is built: a source whose
//    access posture forbids leaving the device (`FactSourceAccess`: not
//    exportable, outside the normal tier in its adjective or its capture-time
//    sensitivity, or vault-class) goes to the local judge, and so does a
//    template with no meaning here, a candidate met while Jev is paused
//    (below), one met with no key in force, and one met with a key the
//    service refused.
// 2. The request is built exactly as the lab's `run_jev_judge.py` built it
//    (`JevRequest`): state = span text, the fact, the template meaning; the
//    `stated` noul with the lab's instructions and criteria; model `jev-latest`.
// 3. One request goes through the transport (`JevTransport`; the product's is
//    `URLSessionJevTransport`, tests use a stub). Any failure (offline, a
//    timeout, rate limited, a redirect, an oversized or malformed answer, any
//    other status or error) sends that candidate to the local judge, never
//    dropping or blocking it; with no local judge it stays unjudged. A
//    failure that names the service or the path to it (offline, timeout,
//    rate limited, transport) pauses Jev for `JevFactJudge.pauseSeconds`, so
//    a dead endpoint costs one timeout a minute, not one per fact; the end of
//    a batch (`releaseModel`) ends the pause. A 401 or 403 refuses the key:
//    nothing more is sent with it until the estate holds another.
// 4. Jev's p(true) is the verdict, against the candidate's group cut
//    (`JevJudgeCuts`): kept at or above it, dropped below
//    (`FactJudgment.jev`).
//
// The key is held in `JevKey`, whose descriptions are redacted. It reaches
// only the transport's `Authorization` header; no failure, log line or
// description carries it.
//
// Rust twin: rust-providers/src/jev_fact_judge.rs.

import Foundation
import FactExtractionKit

/// The Jev judge over an optional local judge (see the file header).
public struct JevFactJudge: FactJudge {
    /// How long Jev rests after a failure that names the service or the path
    /// to it (offline, timeout, rate limited, a transport failure): 60 s. In
    /// that time every candidate goes to the local judge without a request,
    /// so a dead or throttling endpoint costs one timeout a minute rather
    /// than one per fact. An answer the service gave (a status, a
    /// redirect, a malformed or oversized body) does not pause it.
    public static let pauseSeconds: TimeInterval = 60

    /// The on-device judge every candidate Jev does not decide goes to; nil
    /// when the local judge stage is off, which leaves such a candidate
    /// unjudged.
    public let local: (any FactJudge)?
    /// The key in force, read before each request: nil once the estate's
    /// switch is off or its key cleared, so a change stops requests at once
    /// in a running server. The host reads the preferences table.
    private let keySource: @Sendable () async -> JevKey?
    private let transport: any JevTransport
    /// Receives each request that fell back, with its failure (never the key).
    private let failureLog: (@Sendable (JevJudgeFailure) -> Void)?
    /// The clock the pause is measured on; the host's wall clock, a test's
    /// fixed one.
    private let now: @Sendable () -> Date
    private let pause = JevPause()

    /// A Jev judge sending through `transport` with the key `keySource`
    /// answers at each request; `now` is the host's clock for the pause (the
    /// product passes the wall clock, as Rust's host passes `jev_wall_clock`).
    public init(local: (any FactJudge)?, keySource: @escaping @Sendable () async -> JevKey?,
                transport: any JevTransport, failureLog: (@Sendable (JevJudgeFailure) -> Void)? = nil,
                now: @escaping @Sendable () -> Date) {
        self.local = local; self.keySource = keySource; self.transport = transport
        self.failureLog = failureLog; self.now = now
    }

    /// A Jev judge with a fixed key, which nothing can revoke: tests only. The
    /// clock defaults to a fixed instant, so a pause lasts until `releaseModel`.
    public init(local: (any FactJudge)?, key: JevKey, transport: any JevTransport,
                failureLog: (@Sendable (JevJudgeFailure) -> Void)? = nil,
                now: @escaping @Sendable () -> Date = { Date(timeIntervalSince1970: 0) }) {
        self.init(local: local, keySource: { key }, transport: transport, failureLog: failureLog, now: now)
    }

    public func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment {
        // The gate runs before anything is built or sent.
        guard source.permitsLeavingDevice, let meaning = JevTemplateMeanings.meanings[candidate.template],
              !pause.isPaused(at: now()), let key = await keySource(), !pause.isRejected(key) else {
            return try await fallback(candidate, spanText: spanText, source: source)
        }
        let cut = JevJudgeCuts.cut(JevJudgeCuts.group(of: candidate.template))
        do {
            let body = try JevRequest.body(candidate: candidate, spanText: spanText, meaning: meaning)
            let response = try await transport.post(body: body, bearer: key.value)
            return .jev(pTrue: try JevRequest.pTrue(from: response), cut: cut)
        } catch is CancellationError {
            throw CancellationError()
        } catch {
            let failure = error as? JevJudgeFailure ?? .transport(String(describing: type(of: error)))
            if failure.pausesJev { pause.pause(until: now().addingTimeInterval(Self.pauseSeconds)) }
            if failure.rejectsKey { pause.reject(key) }
            failureLog?(failure)
            return try await fallback(candidate, spanText: spanText, source: source)
        }
    }

    /// Lets the local judge's model go between batches, and ends a pause, so
    /// the next batch asks Jev again (a refused key stays refused); Jev holds
    /// no model.
    public func releaseModel() async {
        pause.clear()
        await local?.releaseModel()
    }

    /// The local judge's verdict, or unjudged without one.
    private func fallback(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment {
        guard let local else { return .unjudged }
        return try await local.judge(candidate, spanText: spanText, source: source)
    }

}
