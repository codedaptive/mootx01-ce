import Foundation
import MootCommunityUI
import Testing

// MARK: - Obsidian + Transfer human-language presentation
//
// Regression locks for census items R-C19 and R-C20
// (apps/Mootx01-App/docs/UI_ACCEPTANCE_CENSUS.md) on the presentation values
// the Obsidian sync and Transfer surfaces show. Every daemon reason code those
// surfaces can receive maps through CommunityDaemonReason to a distinct human
// sentence, so the raw wire vocabulary — contract reason slugs
// ("vault-access-revoked", "plan-stale") and app-side adapter codes
// ("source-authorization-unavailable") — is never the default-visible
// explanation.

// MARK: - Reason semantics for the integration surfaces

@Suite("Obsidian + Transfer daemon reason semantics (R-C19, R-C20)")
struct IntegrationDaemonReasonSemantics {

    /// Every distinct-meaning reason code the Obsidian surface can receive
    /// today: the codes CommunityObsidianCoordinator emits plus the app-side
    /// vault adapter codes from DaemonObsidianSyncPort.
    static let obsidianCodes = [
        "vault-authorization-missing",
        "vault-access-revoked",
        "sync-not-retryable",
        "vault-authorization-unavailable",
        "vault-selection-unavailable",
    ]

    /// Transfer reason codes this list checks: the codes
    /// CommunityTransferCoordinator emits that have their own sentence,
    /// including `destination-exists`, `input-malformed` and `job-interrupted`, plus the app-side
    /// source/destination adapter codes from DaemonTransferPort.
    /// `destination-forbidden` and `unexpected-failure` are checked in
    /// CommunityDaemonReasonPresentation.distinctCodes.
    static let transferCodes = [
        "permission-revoked",
        "plan-stale",
        "policy-refused",
        "source-authorization-unavailable",
        "source-selection-unavailable",
        "destination-authorization-unavailable",
        "destination-selection-unavailable",
        "destination-exists",
        "input-malformed",
        "job-interrupted",
        "job-identity-or-payload-mismatch",
    ]

    @Test("every integration-surface reason code maps to a human sentence, never the slug")
    func recognizedCodesAreHuman() {
        for code in Self.obsidianCodes + Self.transferCodes {
            let presented = CommunityDaemonReason(code: code)
            #expect(presented.isRecognized, "\(code) has no mapped explanation")
            let explanation = presented.explanation
            #expect(explanation.contains(" "), "\(code) explanation reads as an identifier")
            #expect(!explanation.contains(code), "\(code) explanation echoes the machine code")
            #expect(!CommunityPresentationSemanticsTests.containsSlugToken(explanation),
                    "\(code) explanation carries a machine slug: \(explanation)")
        }
    }

    @Test("distinct-meaning codes stay distinct across the capture, LAN, and integration surfaces")
    func distinctCodesStayDistinct() {
        let allDistinctCodes = Self.obsidianCodes + Self.transferCodes
            + CommunityDaemonReasonPresentation.distinctCodes
        let explanations = allDistinctCodes.map {
            CommunityDaemonReason(code: $0).explanation
        }
        #expect(Set(explanations).count == allDistinctCodes.count,
                "two different daemon conditions collapse to one sentence")
    }

    @Test("destination already exists explains that nothing was replaced")
    func destinationExistsExplanation() {
        let explanation = CommunityDaemonReason(code: "destination-exists").explanation
        #expect(explanation == "A file with that name is already in the chosen folder. Nothing was replaced. Choose another name.")
    }

    @Test("malformed input explains that nothing was done")
    func inputMalformedExplanation() {
        let explanation = CommunityDaemonReason(code: "input-malformed").explanation
        #expect(explanation == "The request was not in a form the resident daemon accepts, so nothing was done.")
    }

    @Test("an interrupted job explains it will not run again and needs a new plan")
    func jobInterruptedExplanation() {
        let explanation = CommunityDaemonReason(code: "job-interrupted").explanation
        #expect(explanation == "The transfer stopped when the resident daemon stopped, before it finished, and part of it may already be done. The daemon will not run it again. Make a new plan to start the transfer again.")
    }

    @Test("the technical detail always names the exact daemon code")
    func technicalDetailCarriesCode() {
        for code in Self.obsidianCodes + Self.transferCodes {
            #expect(CommunityDaemonReason(code: code).technicalDetail.contains(code))
        }
    }
}
