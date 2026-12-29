import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import ModelRuntimeKit

@Suite struct GliclassSelectorConformanceIntegrationTests {
    @Test("the last label's span ends at <<SEP>> for a text-features member and at the window end otherwise",
          arguments: [(true, [1..<3, 3..<6]), (false, [1..<3, 3..<10])] as [(Bool, [Range<Int>])])
    func lastLabelSpan(textFeatures: Bool, expected: [Range<Int>]) throws {
        let ids: [Int32] = [50_281, 50_368, 7, 50_368, 8, 9, 50_369, 10, 11, 50_282]
        let window = try GliclassPrompt.window(ids, labelCount: 2, tokens: try GliclassPromptEncoder(tokenizerURL: GliclassMetaspaceTokenizerTests.conformance.appendingPathComponent("gliclass_tokenizer_v1.json")).tokens, textFeatures: textFeatures)
        #expect(window.labelSpans == expected)
        #expect(window.separator == 6)
    }

    @Test("the runtime refuses the member's own boundary tokens; another member's are ordinary text",
          arguments: [
              ("gliclass_metaspace_tokenizer_v1.json", "<bos> day", "x", true),
              ("gliclass_metaspace_tokenizer_v1.json", "day", "x <eos>", true),
              ("gliclass_metaspace_tokenizer_v1.json", "day", "x", false),
              ("gliclass_tokenizer_v1.json", "<bos> day", "x <eos>", false),
          ])
    func memberBoundaryMarkers(tokenizer: String, label: String, text: String, reject: Bool) async throws {
        try await offPool {
            let encoder = try GliclassPromptEncoder(tokenizerURL: GliclassMetaspaceTokenizerTests.conformance.appendingPathComponent(tokenizer))
            let backend = GliclassRuntimeBackend(encoder: encoder, shape: GliclassSelectorFixture.fourteenLabels, textFeatures: false,
                                                 scorer: StubScorer(logits: []))
            let request = GliclassSelectorFixture.request(labels: [label], text: text)
            if reject {
                await #expect(throws: RuntimeFailure.reservedMarker) { try await backend.classify(request) }
            } else {
                #expect(try await backend.classify(request).scores.count == 1)
            }
        }
    }
}
