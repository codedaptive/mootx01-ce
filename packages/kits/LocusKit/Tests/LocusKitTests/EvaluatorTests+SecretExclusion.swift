import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension EvaluatorTests {

    // MARK: - Secret-exclusion proofs

    @Test("Secret exclusion: secret drawer absent from unconstrained recall")
    func secretExclusion_unconstrainedRecall() async throws {
        // A `secret`-sensitivity drawer must never appear when the caller
        // supplies no sensitivity filter. The default ceiling (.elevated) is
        // below secret, so no claims are required to enforce this exclusion.
        let estate = try await makeEstate()
        let dSecret = try await captureAndConfirm(
            frame(content: "secret-row", sensitivity: .secret), into: estate
        )
        let dNormal = try await captureAndConfirm(
            frame(content: "normal-row", sensitivity: .normal), into: estate
        )
        let stream = await estate.recall(RecallFrame(filterChain: []), now: TestInstant.now)
        let rows = await drain(stream)
        #expect(!rows.contains(where: { $0.id == dSecret.id }),
            "secret drawer must be absent from unconstrained recall")
        #expect(rows.contains(where: { $0.id == dNormal.id }),
            "normal drawer must appear in unconstrained recall")
    }

    @Test("Secret exclusion: secret drawer absent under other-axis filter chains")
    func secretExclusion_otherAxisChains() async throws {
        // A shipped-surface chain that constrains other axes but NOT sensitivity
        // must still exclude secret-sensitivity drawers via the default ceiling.
        // Representative chains: [.unconfirmed], [.contentMatches(...)].
        let estate = try await makeEstate()
        // unconfirmed drawer with secret sensitivity (provenance not yet confirmed)
        let secretCapture = frame(content: "secret-unconfirmed", sensitivity: .secret)
        let dSecret = try await estate.capture(secretCapture, now: Date(timeIntervalSince1970: 1_700_000_000))
        // confirmed drawer with normal sensitivity for comparison
        let dNormal = try await captureAndConfirm(
            frame(content: "normal-content", sensitivity: .normal), into: estate
        )
        // Chain that constrains provenance axis (not sensitivity) — default ceiling applies.
        let stream1 = await estate.recall(
            RecallFrame(filterChain: [.unconfirmed]),
            now: TestInstant.now
        )
        let rows1 = await drain(stream1)
        #expect(!rows1.contains(where: { $0.id == dSecret.id }),
            "secret drawer must be excluded even under .unconfirmed chain")

        // Chain that constrains content axis — default sensitivity ceiling applies.
        let stream2 = await estate.recall(
            RecallFrame(filterChain: [.contentMatches("normal-content")]),
            now: TestInstant.now
        )
        let rows2 = await drain(stream2)
        #expect(rows2.contains(where: { $0.id == dNormal.id }),
            "normal drawer must appear under .contentMatches chain")
        // The secret+unconfirmed drawer would not match the content filter anyway,
        // but verify no secret drawer leaks through any content-matching path
        // by adding one with matching content.
        let dSecretMatching = try await estate.capture(
            frame(content: "normal-content", sensitivity: .secret),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let stream3 = await estate.recall(
            RecallFrame(filterChain: [.contentMatches("normal-content")]),
            now: TestInstant.now
        )
        let rows3 = await drain(stream3)
        #expect(!rows3.contains(where: { $0.id == dSecretMatching.id }),
            "secret drawer must be absent even when content matches, sensitivity axis unconstraining")
    }

    @Test("Secret reachable only by explicit sensitivity constraint")
    func secretReachable_withExplicitSensitivityConstraint() async throws {
        // A secret-sensitivity drawer IS returned when the caller explicitly
        // constrains the sensitivity axis to include secret — both `.sensitivity(.secret)`
        // (exact match) and `.sensitivityAtMost(.secret)` (ceiling at secret).
        let estate = try await makeEstate()
        let dSecret = try await captureAndConfirm(
            frame(content: "secret-row", sensitivity: .secret), into: estate
        )

        // Exact-match form: `.sensitivity(.secret)` — includes only drawers at exactly secret.
        let stream1 = await estate.recall(
            RecallFrame(filterChain: [.sensitivity(.secret),
                                      .currentlyBelieve, .userConfirmed]),
            now: TestInstant.now
        )
        let rows1 = await drain(stream1)
        #expect(rows1.contains(where: { $0.id == dSecret.id }),
            "secret drawer must be present under explicit .sensitivity(.secret) constraint")

        // Ceiling form: `.sensitivityAtMost(.secret)` — includes all tiers up to secret.
        let stream2 = await estate.recall(
            RecallFrame(filterChain: [.sensitivityAtMost(.secret),
                                      .currentlyBelieve, .userConfirmed]),
            now: TestInstant.now
        )
        let rows2 = await drain(stream2)
        #expect(rows2.contains(where: { $0.id == dSecret.id }),
            "secret drawer must be present under explicit .sensitivityAtMost(.secret) constraint")
    }
}
