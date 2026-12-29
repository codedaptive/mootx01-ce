import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders
import FactExtractionKitTestSupport

/// The standalone Arctic selector package's routing rule
/// (`ArcticSelectorManifest.findings`): the shared
/// `arctic_selector_policy_v1.json` vector, run by both ports (Rust:
/// `rust-providers/tests/arctic_selector_policy_conformance.rs`), and the
/// manifest's optional policy fields.
@Suite struct ArcticSelectorPolicyConformanceTests {
    @Test("the standalone Arctic list: threshold, top-k, ties by name, variants, list order")
    func policyVector() throws {
        let url = TemplateProjectionConformanceTests.conformance.appendingPathComponent("arctic_selector_policy_v1.json")
        let vector = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        let cases = try #require(vector["cases"] as? [[String: Any]])
        #expect(cases.count == 10)
        for item in cases {
            let name = try #require(item["name"] as? String)
            let categories = try #require(item["categories"] as? [String: NSNumber]).mapValues(\.doubleValue)
            let variants = try #require(item["variants"] as? [String: [String: NSNumber]]).mapValues { $0.mapValues(\.doubleValue) }
            let threshold = try #require((item["threshold"] as? NSNumber)?.doubleValue)
            let topK = (item["top_k"] as? NSNumber)?.intValue
            let run = { try ArcticSelectorManifest.findings(categories: categories, variants: variants, threshold: threshold, topK: topK) }
            if item["error"] as? Bool == true {
                #expect(throws: FactExtractionError.self, "\(name)") { try run() }
                continue
            }
            let expected = try #require(item["expected"] as? [[String: Any]]).map {
                FactTemplateFinding(template: $0["template"] as! String, variant: $0["variant"] as? String,
                    confidence: ($0["confidence"] as! NSNumber).doubleValue)
            }
            #expect(try run() == expected, "\(name)")
        }
    }

    @Test("the Arctic manifest's optional threshold and top_k are read and range-checked")
    func arcticPolicyFields() throws {
        for (extra, threshold, topK) in [([String: Any](), nil, nil), (["threshold": 0.4, "top_k": 2], 0.4, 2)] as [([String: Any], Double?, Int?)] {
            let directory = try arcticPackage(conformance: TemplateProjectionConformanceTests.conformance, extra: extra)
            defer { try? FileManager.default.removeItem(at: directory) }
            let manifest = try ArcticSelectorManifest(directory: directory)
            #expect(manifest.threshold == threshold && manifest.topK == topK)
        }
        for extra in [["threshold": 0.0], ["threshold": 1.0], ["top_k": 0]] as [[String: Any]] {
            let directory = try arcticPackage(conformance: TemplateProjectionConformanceTests.conformance, extra: extra)
            defer { try? FileManager.default.removeItem(at: directory) }
            #expect(throws: FactExtractionError.invalidRequest("invalid selector package manifest")) {
                try ArcticSelectorManifest(directory: directory)
            }
        }
    }
}
