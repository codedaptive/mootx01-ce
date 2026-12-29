import Foundation
import MootCommunityUI
import Testing

// MARK: - Setup + shell lifecycle human-language presentation
//
// Regression locks for census items R-C1 and R-C13 through R-C15
// (apps/Mootx01-App/docs/UI_ACCEPTANCE_CENSUS.md) on the presentation values
// the Community shell status line, the estate setup surface, and the review
// wire adapter show: every lifecycle and review reason code maps through
// CommunityDaemonReason to a distinct human sentence, so raw daemon reason
// slugs ("estate-missing") are never the default-visible explanation.

// MARK: - Lifecycle reason presentation semantics

@Suite("Lifecycle + review reason presentation (R-C1, R-C13…R-C15)")
struct LifecycleReasonSemantics {

    /// Every distinct-meaning lifecycle and review reason code these surfaces
    /// can receive today: the daemon's estate-lifecycle blocked vocabulary
    /// (the contract's reasonCodes, as the lifecycle open path and endpoint
    /// guards emit them), the app-synthesized identity-mismatch condition,
    /// and the review wire adapter's own codes.
    static let lifecycleCodes = [
        // Daemon estate-lifecycle blocked vocabulary (contract reasonCodes).
        "estate-missing",
        "estate-corrupt",
        "estate-incompatible",
        "estate-key-missing",
        "posture-mismatch",
        "format-unsupported",
        "migration-required",
        "migration-interrupted",
        "operation-cancelled",
        "authority-insufficient",
        "action-refused",
        // App-synthesized: setup receipt names a different estate than the
        // authenticated daemon connection (CommunityAppModel.start).
        "estate-identity-mismatch",
        // Review wire-adapter codes (DaemonReviewCenterPort).
        "incomplete-daemon-response",
        "session-kind-mismatch",
    ]

    @Test("every lifecycle reason code maps to a human sentence, never the slug")
    func lifecycleCodesAreHuman() {
        for code in Self.lifecycleCodes {
            let presented = CommunityDaemonReason(code: code)
            #expect(presented.isRecognized, "\(code) has no mapped explanation")
            let explanation = presented.explanation
            #expect(explanation.contains(" "), "\(code) explanation reads as an identifier")
            #expect(!explanation.contains(code), "\(code) explanation echoes the machine code")
            #expect(!CommunityPresentationSemanticsTests.containsSlugToken(explanation),
                    "\(code) explanation carries a machine slug: \(explanation)")
        }
    }

    @Test("distinct lifecycle conditions get distinct explanations")
    func lifecycleCodesStayDistinct() {
        let explanations = Self.lifecycleCodes.map {
            CommunityDaemonReason(code: $0).explanation
        }
        #expect(Set(explanations).count == Self.lifecycleCodes.count,
                "two different lifecycle conditions collapse to one sentence")
    }

    @Test("the technical detail always names the exact lifecycle code")
    func technicalDetailCarriesCode() {
        for code in Self.lifecycleCodes {
            #expect(CommunityDaemonReason(code: code).technicalDetail.contains(code))
        }
    }
}
