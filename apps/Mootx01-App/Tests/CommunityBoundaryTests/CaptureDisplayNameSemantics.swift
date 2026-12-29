import Foundation
import MootCommunityUI
import Testing

// Regression locks for census items R-C2, R-C3 and R-C4
// (apps/Mootx01-App/docs/UI_ACCEPTANCE_CENSUS.md): capture sensitivity levels and
// refused fields present as human language, never as raw enum rawValues.

// MARK: - Capture display-name semantics

@Suite("Capture sensitivity and refused-field display names (R-C2…R-C4)")
struct CaptureDisplayNameSemantics {


    @Test("the eye and VoiceOver receive the same sensitivity name")
    func sensitivityNamesAgreeWithAccessibility() {
        for sensitivity in CommunityCaptureSensitivity.allCases {
            #expect(sensitivity.displayName == sensitivity.accessibilityLabel)
        }
    }

    static let everyField: [CommunityCaptureRefusedField] = [
        .destination, .sensitivity, .exportEligibility, .lanEligibility, .content, .daemon,
    ]

    @Test("every refused-field display name is human, distinct, and slug-free")
    func refusedFieldDisplayNames() {
        var seen: Set<String> = []
        for field in Self.everyField {
            let name = field.displayName
            #expect(!name.isEmpty)
            #expect(!name.contains("-"), "\(field) display name \(name) still carries the wire slug shape")
            #expect(name != field.rawValue, "\(field) display name is the bare wire value")
            #expect(!CommunityPresentationSemanticsTests.containsSlugToken(name))
            seen.insert(name)
        }
        #expect(seen.count == Self.everyField.count, "two refused fields share one display name")
    }
}
