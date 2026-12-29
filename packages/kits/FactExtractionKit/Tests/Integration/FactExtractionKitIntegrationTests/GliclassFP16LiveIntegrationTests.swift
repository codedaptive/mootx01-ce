#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import Testing

@Suite struct GliclassFP16LiveIntegrationTests {
    private struct Reference: Decodable {
        struct Span: Decodable {
            let rowID: String
            let spanIndex: Int
            let text: String
            let inputIDs: [Int32]
            let probabilities: [Double]
            enum CodingKeys: String, CodingKey {
                case rowID = "row_id", spanIndex = "span_index", text, inputIDs = "input_ids", probabilities
            }
        }
        let labels: [String]
        let labelTexts: [String]
        let temperature: Double
        let length: Int
        let spans: [Span]
        enum CodingKeys: String, CodingKey {
            case labels, labelTexts = "label_texts", temperature, length, spans
        }
    }

    @Test(.enabled(if: ProcessInfo.processInfo.environment["MOOT_GLICLASS_FP16_MEMBER"]?.isEmpty == false,
                   "set MOOT_GLICLASS_FP16_MEMBER to the member folder"))
    func scoresReferenceSpans() async throws {
        let folder = URL(fileURLWithPath: try #require(ProcessInfo.processInfo.environment["MOOT_GLICLASS_FP16_MEMBER"]), isDirectory: true)
        try reportReceipt(folder: folder)
        let parity = try ReceiptParity(directory: folder)
        let manifest = try GliclassMemberManifest(directory: folder, runtime: "gliclass-coreai")
        let referenceURL = folder.appendingPathComponent("reference.json")
        try #require(FileManager.default.fileExists(atPath: referenceURL.path),
                     "MOOT_GLICLASS_FP16_MEMBER folder has no reference.json: \(folder.path)")
        let reference = try JSONDecoder().decode(Reference.self, from: Data(contentsOf: referenceURL))
        try #require(reference.labels == manifest.labels)
        try #require(reference.labelTexts.count == manifest.labels.count)
        try #require(reference.length == manifest.sequenceLength)
        try #require(!reference.spans.isEmpty)
        let encoder = try GliclassPromptEncoder(tokenizerURL: folder.appendingPathComponent("tokenizer.json"))
        let scorer = try await CoreAIGliclassWindowScorer(modelURL: folder.appendingPathComponent("selector.aimodel"),
            shape: manifest.shape, textFeatures: manifest.textFeatures, pad: encoder.tokens.pad, unit: .neuralEngine)
        let labelCount = manifest.labels.count
        var maximum = 0.0
        for span in reference.spans {
            #expect(encoder.ids(labels: reference.labelTexts, text: span.text) == span.inputIDs, "\(span.rowID)#\(span.spanIndex)")
            #expect(span.probabilities.count == labelCount)
            let window = try GliclassPrompt.window(span.inputIDs, labelCount: labelCount, tokens: encoder.tokens,
                                                   textFeatures: manifest.textFeatures)
            let logits = try await scorer.logits(for: window)
            #expect(logits.count == labelCount)
            #expect(logits.allSatisfy { $0.isFinite })
            for (logit, expected) in zip(logits, span.probabilities) {
                maximum = max(maximum, abs(1 / (1 + exp(-Double(logit) / manifest.temperature)) - expected))
            }
        }
        await scorer.unload()
        let decision = ParityDecision.of(withinBar: parity.withinBar, gap: maximum, bar: 0.01)
        print("GLiClass FP16 \(folder.lastPathComponent) max |sigmoid(logit/T) - reference probability|: \(maximum) "
              + "over \(reference.spans.count) spans, within 0.01: \(maximum <= 0.01) (text_features \(manifest.textFeatures), "
              + "manifest T \(manifest.temperature), reference T \(reference.temperature)) \(parity.report) parity=\(decision)")
        #expect(decision != .overBar, "max_abs \(maximum)")
    }

    private func reportReceipt(folder: URL) throws {
        guard FileManager.default.fileExists(atPath: ModelPackageReceipt.url(in: folder).path) else {
            print("GLiClass FP16 \(folder.lastPathComponent) receipt: no \(ModelPackageReceipt.fileName)")
            return
        }
        let receipt = try ModelPackageReceipt(in: folder)
        let raw = try JSONSerialization.jsonObject(with: Data(contentsOf: ModelPackageReceipt.url(in: folder)))
        let json = try #require(raw as? [String: Any])
        let recorded = { (key: String) in json[key].map { "\($0)" } ?? "absent" }
        print("GLiClass FP16 \(folder.lastPathComponent) receipt: measured_peak_bytes \(receipt.measuredPeakBytes), "
              + "reference_max_abs_probability \(recorded("reference_max_abs_probability")), "
              + "reference_spans \(recorded("reference_spans"))")
    }
}
#endif
