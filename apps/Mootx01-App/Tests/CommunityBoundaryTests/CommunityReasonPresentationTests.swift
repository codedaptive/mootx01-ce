import Foundation
import MootCommunityUI
import Testing

// MARK: - Capture + LAN human-language presentation
//
// Regression locks for census items R-C5 and R-C22
// (apps/Mootx01-App/docs/UI_ACCEPTANCE_CENSUS.md) on the presentation values
// the Community capture and LAN surfaces show: daemon reason codes present as
// human language. Contract reason slugs ("privacy-escalation",
// "lan-authority-missing") are never the default-visible explanation.
// Sensitivity-level and refused-field names (R-C2…R-C4) are locked in
// CaptureDisplayNameSemantics.swift.

// MARK: - Reason presentation semantics

@Suite("Community daemon reason presentation (R-C5, R-C22)")
struct CommunityDaemonReasonPresentation {

    /// Every distinct-meaning reason code the capture and LAN surfaces can
    /// receive today: the contract reasonCodes the two daemon coordinators
    /// emit plus the daemon-side fallbacks.
    static let distinctCodes = [
        "capture-content-invalid",
        "destination-stale",
        "destination-forbidden",
        "privacy-escalation",
        "request-conflict",
        "lan-authority-missing",
        "lan-network-unavailable",
        "lan-policy-forbidden",
        "lan-credential-expired",
        "unexpected-failure",
        "daemon-blocked",
        "daemon-refused",
        "daemon-result-ambiguous",
    ]

    /// App-side wire-adapter codes: one shared truthful sentence (the app
    /// cannot distinguish an unreachable daemon from an unreadable response
    /// beyond what these codes already say).
    static let wireCodes = [
        "daemon-unavailable",
        "daemon-unavailable-or-malformed",
        "daemon-call-failed",
        "malformed-daemon-response",
    ]

    @Test("every surface reason code maps to a human sentence, never the slug")
    func recognizedCodesAreHuman() {
        for code in Self.distinctCodes + Self.wireCodes {
            let presented = CommunityDaemonReason(code: code)
            #expect(presented.isRecognized, "\(code) has no mapped explanation")
            let explanation = presented.explanation
            #expect(explanation.contains(" "), "\(code) explanation reads as an identifier")
            #expect(!explanation.contains(code), "\(code) explanation echoes the machine code")
            #expect(!CommunityPresentationSemanticsTests.containsSlugToken(explanation),
                    "\(code) explanation carries a machine slug: \(explanation)")
        }
    }

    @Test("an unknown code is presented honestly, with the code as labeled detail only")
    func unknownCodeIsHonest() {
        let presented = CommunityDaemonReason(code: "brand-new-condition")
        #expect(!presented.isRecognized)
        #expect(presented.explanation.contains(" "))
        #expect(!presented.explanation.contains("brand-new-condition"),
                "the fallback sentence must not smuggle the slug into prose")
        #expect(!CommunityPresentationSemanticsTests.containsSlugToken(presented.explanation))
        #expect(presented.technicalDetail.contains("brand-new-condition"),
                "the labeled technical detail must preserve the exact code")
        #expect(presented.technicalDetail != "brand-new-condition",
                "the technical detail must be labeled, not the bare code")
    }

    @Test("a forbidden destination explains capture and export refusals")
    func destinationForbiddenExplanation() {
        let explanation = CommunityDaemonReason(code: "destination-forbidden").explanation
        #expect(explanation == "The chosen destination or file name is not one the resident daemon accepts.")
    }

    @Test("the technical detail always names the exact daemon code")
    func technicalDetailCarriesCode() {
        for code in Self.distinctCodes {
            #expect(CommunityDaemonReason(code: code).technicalDetail.contains(code))
        }
    }

    @Test("duplicate review refusals have distinct human explanations and labeled codes")
    func duplicateReviewRefusalReasonsAreHuman() {
        let codes = ["ever-accepted", "above-unlock"]
        let unknown = CommunityDaemonReason(code: "synthetic-unknown-reason").explanation
        for code in codes {
            let reason = CommunityDaemonReason(code: code)
            #expect(reason.isRecognized, "\(code) has no mapped explanation")
            #expect(reason.explanation.contains(" "))
            #expect(!reason.explanation.contains(code))
            #expect(!CommunityPresentationSemanticsTests.containsSlugToken(reason.explanation))
            #expect(reason.explanation != unknown, "\(code) uses the unknown reason explanation")
            #expect(reason.technicalDetail.contains(code))
            #expect(reason.technicalDetail != code, "\(code) technical detail must be labeled")
        }
        #expect(CommunityDaemonReason(code: "ever-accepted").explanation
                != CommunityDaemonReason(code: "above-unlock").explanation)
    }
}
