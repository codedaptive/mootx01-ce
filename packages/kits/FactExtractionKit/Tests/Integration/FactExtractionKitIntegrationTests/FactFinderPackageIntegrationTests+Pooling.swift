import CryptoKit
import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitTestSupport
@testable import FactExtractionKitProviders
import ModelRuntimeKit

extension FactFinderPackageIntegrationTests {
    @Test("the member manifest's pooling rows, hidden features and scores match the exact shared vector")
    func poolingVector() throws {
        let url = Self.conformance.appendingPathComponent("kgf_finders_v2.json")
        let cases = try JSONDecoder().decode(PoolingVector.self, from: Data(contentsOf: url)).pooling.cases
        #expect(cases.count == 4)
        let directory = try Self.package()
        defer { try? FileManager.default.removeItem(at: directory) }
        var scoresByCase: [String: [Float]] = [:]
        for item in cases {
            let manifest = try GliclassMemberManifest(directory: directory.appendingPathComponent(item.member), runtime: "gliclass-coreai")
            let shape = manifest.shape
            #expect(manifest.classTokenPooling.rawValue == item.expected.class_token_pooling, "\(item.name)")
            #expect(shape.classTokenPooling == manifest.classTokenPooling, "\(item.name)")
            let window = GliclassWindow(ids: item.window.ids,
                labelSpans: item.window.label_spans.map { $0[0]..<$0[1] }, separator: item.window.separator)
            let pool = try GliclassWindowInputs(window: window, shape: shape, pad: 50_283, textFeatures: manifest.textFeatures).pool
            #expect(pool.count == shape.labelCapacity * shape.sequenceLength, "\(item.name)")
            #expect(item.hidden.count == window.ids.count)
            #expect(item.hidden.allSatisfy { $0.count == item.text.count })
            #expect(item.expected.pool.count == window.labelSpans.count)
            var pooled = [[Float]]()
            for (label, expectedRow) in item.expected.pool.enumerated() {
                let row = Array(pool[(label * shape.sequenceLength)..<((label + 1) * shape.sequenceLength)])
                #expect(row == expectedRow + Array(repeating: 0, count: shape.sequenceLength - expectedRow.count), "\(item.name) label \(label)")
                pooled.append(item.text.indices.map { hiddenIndex in
                    window.ids.indices.reduce(Float(0)) { $0 + row[$1] * item.hidden[$1][hiddenIndex] }
                })
            }
            #expect(pooled == item.expected.pooled, "\(item.name)")
            let scores = pooled.map { features in
                item.text.indices.reduce(Float(0)) { $0 + features[$1] * item.text[$1] }
            }
            #expect(scores == item.expected.scores, "\(item.name)")
            scoresByCase[item.name] = scores
            let sparse = GliclassWindow(ids: window.ids, labelSpans: Array(window.labelSpans.prefix(1)), separator: window.separator)
            let sparsePool = try GliclassWindowInputs(window: sparse, shape: shape, pad: 50_283, textFeatures: manifest.textFeatures).pool
            #expect(sparsePool.dropFirst(shape.sequenceLength).allSatisfy { $0 == 0 }, "\(item.name) unused rows")
        }
        #expect(scoresByCase["first_two_and_four_token_spans"] != scoresByCase["average_two_and_four_token_spans"])
    }
}
