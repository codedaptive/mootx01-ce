import CryptoKit
import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitTestSupport
@testable import FactExtractionKitProviders
import ModelRuntimeKit

extension FactFinderPackageIntegrationTests {
    @Test("package validation: one case per package rule")
    func packageRules() async throws {
        try await offPool { () throws -> Void in
            let cases = try #require(try Self.packageVector()["cases"] as? [[String: Any]])
            #expect(cases.count == 92)
            let poolingRules: Set<String> = ["gliclass_schema_version_1", "gliclass_pooling_absent",
                "gliclass_pooling_unknown", "gliclass_pooling_capitalised",
                "gliclass_pooling_object_first", "gliclass_pooling_object_empty"]
            var exercisedPoolingRules = Set<String>()
            for item in cases {
                let name = try #require(item["name"] as? String)
                let directory = try Self.package(edits: item["edits"] as? [[String: Any]] ?? [])
                defer { try? FileManager.default.removeItem(at: directory) }
                let valid: Bool? = item["valid"] as? Bool
                if valid == true {
                    do {
                    let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
                    let spanBudget: Int? = item["span_budget"] as? Int
                    #expect(package.spanBudget == spanBudget, "\(name)")
                    let expectedLengths: [Int] = ["arctic_schema2_two_sizes", "span_budget_2046"].contains(name) ? [512, 2048]
                        : name == "arctic_budget_boundary" ? [102] : [512]
                    #expect(package.finders[0].variants[1].seeds[0].arctic?.sequenceLengths == expectedLengths, "\(name)")
                    let expectedFinders: [String] = ["fact", "factoid"]
                    #expect(package.finders.map(\.name) == expectedFinders)
                    let mode: String? = item["mode"] as? String
                    #expect(package.router.mode.rawValue == mode, "\(name)")
                    #expect(package.router.ceiling == 10)
                    let levelReport: String? = item["level_report"] as? String
                    #expect(package.qualityLevelReport == levelReport, "\(name)")
                    let expectedMembers: [String] = ["fact_gliclass_plain_s42", "fact_arctic_plain_s42",
                        "factoid_gliclass_plain_s42", "factoid_gliclass_plain_s43", "factoid_arctic_plain_s42"]
                    #expect(package.members.map(\.seed.name) == expectedMembers)
                    let expectedKinds: [FactFinderMember] = [.gliclass, .arctic]
                    #expect(package.finders[1].variants.map(\.kind) == expectedKinds)
                    let expectedShape = GliclassRuntimeShape(labelCapacity: 2, sequenceLength: 1088, temperature: 1.25, classTokenPooling: .first)
                    #expect(package.finders[1].variants[0].seeds[0].gliclass?.shape == expectedShape)
                    let expectedTemperature: Double = 0.75
                    #expect(package.finders[1].variants[1].seeds[0].arctic?.temperature == expectedTemperature)
                    let expectedTrusted: [String: String] = ["event": "fact_gliclass_plain", "purchase": "fact_gliclass_plain"]
                    #expect(package.finders[0].router.trusted == expectedTrusted)
                    // A mapped kind's strong variant is its trusted one; an unmapped kind keeps the config's.
                    let expectedAge: String = package.levelMap == nil ? "factoid_gliclass_plain" : "factoid_arctic_plain"
                    #expect(package.finders[1].router.trusted["age"] == expectedAge)
                    let expectedBirthday: String = "factoid_gliclass_plain"
                    #expect(package.finders[1].router.trusted["birthday"] == expectedBirthday)
                    let expectedTemplates: [String] = ["age", "birthday", "event", "purchase"]
                    #expect(package.library.templates.keys.sorted() == expectedTemplates)
                    } catch {
                        Issue.record("\(name) refused: \(error)")
                    }
                    continue
                }
                let error = try #require(item["error"] as? String)
                do {
                    _ = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
                    Issue.record("\(name) was accepted")
                } catch FactExtractionError.invalidRequest(let reason) {
                    #expect(reason.contains(error), "\(name): \(reason)")
                    if poolingRules.contains(name) {
                        #expect(reason == "invalid GLiClass finder member", "\(name)")
                        exercisedPoolingRules.insert(name)
                    }
                }
            }
            #expect(exercisedPoolingRules == poolingRules)
            // A seed directory that links out of the package is refused, though its name is a valid id.
            let linked = try Self.package()
            defer { try? FileManager.default.removeItem(at: linked) }
            let outside = linked.deletingLastPathComponent().appendingPathComponent("outside-\(UUID().uuidString)")
            try FileManager.default.moveItem(at: linked.appendingPathComponent("fact_arctic_plain_s42"), to: outside)
            defer { try? FileManager.default.removeItem(at: outside) }
            try FileManager.default.createSymbolicLink(at: linked.appendingPathComponent("fact_arctic_plain_s42"), withDestinationURL: outside)
            let linkRefusal: FactExtractionError = .invalidRequest("invalid finder members")
            #expect(throws: linkRefusal) { () throws -> FactFinderPackage in
                try FactFinderPackage(directory: linked, runtime: "gliclass-coreai")
            }
            // A Rust (candle) member is not a Swift member.
            let candle = try Self.package(runtime: "gliclass-candle")
            defer { try? FileManager.default.removeItem(at: candle) }
            let candleRefusal: FactExtractionError = .invalidRequest("invalid GLiClass finder member")
            let loadCandle: () throws -> FactFinderPackage = {
                try FactFinderPackage(directory: candle, runtime: "gliclass-coreai")
            }
            #expect(throws: candleRefusal, performing: loadCandle)
        }
    }

    @Test("a GLiClass member's tokenizer and boundary tokens gate the package", arguments: [
        ("gliclass_tokenizer_absent", "invalid GLiClass finder member"),
        ("gliclass_tokenizer_without_template", "invalid GLiClass finder member"),
        ("label_text_holds_open_boundary_token", "invalid finder labels"),
        ("label_text_holds_close_boundary_token", "invalid finder labels"),
    ])
    func aGliclassMembersTokenizerAndBoundaryTokensGateThePackage(_ name: String, _ refusal: String) throws {
        let cases = try #require(try Self.packageVector()["cases"] as? [[String: Any]])
        let edits = try #require(cases.first { $0["name"] as? String == name }?["edits"] as? [[String: Any]])
        let directory = try Self.package(edits: edits)
        defer { try? FileManager.default.removeItem(at: directory) }
        #expect(throws: FactExtractionError.invalidRequest(refusal)) {
            try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        }
        let clean = try Self.package()
        defer { try? FileManager.default.removeItem(at: clean) }
        _ = try FactFinderPackage(directory: clean, runtime: "gliclass-coreai")
    }
}
