import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitTestSupport

/// Contract C16 v3 conformance: the finder router against project 2's fixture
/// (`kgf_router_parity_v2.json`, exported by the reference generator, `finders/p2_router.py`
/// 7849f4d over `kgf_router_config_v2.json`) and the score byte against
/// `signal_quant_v1.json`. The Rust port reads the same files
/// (`rust/tests/fact_router_conformance.rs`).
@Suite struct FactFinderRouterConformanceTests {
    static func json(_ name: String) throws -> [String: Any] {
        let url = TemplateProjectionConformanceTests.conformance.appendingPathComponent(name)
        return try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
    }

    static func config() throws -> FactRouterConfig {
        let url = TemplateProjectionConformanceTests.conformance.appendingPathComponent("kgf_router_config_v2.json")
        return try FactRouterConfig(data: Data(contentsOf: url))
    }

    /// Every record of the fixture: group, its row, and its score bytes.
    static func records() throws -> [(group: String, row: [String: Any], bytes: [String: [String: UInt8]])] {
        let groups = try #require(try json("kgf_router_parity_v2.json")["groups"] as? [String: [String: Any]])
        var out: [(String, [String: Any], [String: [String: UInt8]])] = []
        for (name, group) in groups.sorted(by: { $0.key < $1.key }) {
            for row in try #require(group["records"] as? [[String: Any]]) {
                let scores = try #require(row["scores"] as? [String: [String: [String: Any]]])
                out.append((name, row, scores.mapValues { $0.mapValues { UInt8(($0["byte"] as! NSNumber).intValue) } }))
            }
        }
        return out
    }

    static func check(_ output: FactRouterOutput, _ expected: [String: Any], _ label: String) throws {
        let bins = try #require(expected["bins"] as? [String: Any])
        #expect(Set(output.bins.keys) == Set(bins.keys), "\(label) scored templates")
        for (template, bin) in bins {
            #expect(output.bins[template].flatMap { $0 } == (bin as? NSNumber)?.intValue, "\(label) bin of \(template)")
        }
        #expect(output.send.map(\.template) == (expected["send"] as? [String]), "\(label) send")
        let detail = try #require(expected["send_detail"] as? [[String: Any]])
        #expect(output.send.map(\.bin) == detail.map { ($0["bin"] as! NSNumber).intValue }, "\(label) send bins")
        #expect(output.send.map(\.sort) == detail.map { ($0["sort"] as! NSNumber).intValue }, "\(label) send order values")
        let bitmaps = try #require(expected["bitmaps"] as? [String: NSNumber])
        #expect(output.bitmaps == (1...3).map { bitmaps["bin\($0)"]!.int64Value }, "\(label) bitmaps")
    }

    @Test func scoreBytesMatchTheBoundaryVector() throws {
        let vector = try Self.json("signal_quant_v1.json")
        // Bit patterns, because JSONSerialization does not parse every double exactly.
        let bits = { (hex: String) in UInt64(hex, radix: 16)! }
        let boundaries = try #require(vector["boundary_bits"] as? [String]).map(bits)
        #expect(FactSignalQuant.boundaries.map(\.bitPattern) == boundaries)
        for probe in try #require(vector["probe_bits"] as? [[Any]]) {
            let p = Double(bitPattern: bits(probe[0] as! String))
            #expect(FactSignalQuant.byte(p) == UInt8((probe[1] as! NSNumber).intValue), "byte of \(p)")
        }
    }

    @Test func everyFixtureScoreEncodesToItsByte() throws {
        let groups = try #require(try Self.json("kgf_router_parity_v2.json")["groups"] as? [String: [String: Any]])
        var count = 0
        for group in groups.values {
            for row in try #require(group["records"] as? [[String: Any]]) {
                for byTemplate in try #require(row["scores"] as? [String: [String: [String: NSNumber]]]).values {
                    for score in byTemplate.values {
                        #expect(FactSignalQuant.byte(score["p"]!.doubleValue) == UInt8(score["byte"]!.intValue))
                        count += 1
                    }
                }
            }
        }
        #expect(count > 4000)
    }

    @Test func theFixtureRoutesExactlyInBothModes() throws {
        let config = try Self.config()
        var checked = 0
        for (group, row, bytes) in try Self.records() {
            let expected = try #require(row["expected"] as? [String: [String: Any]])
            for mode in FactRouterThresholdMode.allCases {
                let output = FactFinderRouter.route(bytes: bytes, group: config.groups[group]!, mode: mode,
                                                    ceiling: config.ceiling)
                try Self.check(output, try #require(expected[mode.rawValue]), "\(row["record"]!) \(mode)")
                checked += 1
            }
        }
        // 50 validation and 5 edge records per group, two modes each.
        #expect(checked == 220)
    }

    @Test func theCeilingIsNotAFill() throws {
        let config = try Self.config()
        for (group, row, bytes) in try Self.records() {
            let output = FactFinderRouter.route(bytes: bytes, group: config.groups[group]!, mode: .bins, ceiling: config.ceiling)
            let candidates = output.bins.values.compactMap { $0 }.count
            // Every candidate is sent up to the ceiling, never more, and nothing else is.
            #expect(output.send.count == min(candidates, config.ceiling), "\(row["record"]!)")
        }
        let edges = try Self.records().filter { ($0.row["kind"] as? String)?.hasPrefix("edge:") == true }
        for (group, row, bytes) in edges {
            let output = FactFinderRouter.route(bytes: bytes, group: config.groups[group]!, mode: .bins, ceiling: config.ceiling)
            switch row["kind"] as! String {
            case "edge:no_candidates": #expect(output.send.isEmpty)
            case "edge:more_than_ten": #expect(output.send.count == 10 && output.bins.values.compactMap { $0 }.count == 14)
            case "edge:bin3_only": #expect(output.send.count == 4 && output.send.allSatisfy { $0.bin == 3 })
            default: break
            }
        }
    }

    @Test func eachCandidateLandsInOneBin() throws {
        let config = try Self.config()
        for (group, _, bytes) in try Self.records() {
            for mode in FactRouterThresholdMode.allCases {
                let g = config.groups[group]!
                let output = FactFinderRouter.route(bytes: bytes, group: g, mode: mode, ceiling: 64)
                let b = output.bitmaps
                #expect(b[0] & b[1] == 0 && b[0] & b[2] == 0 && b[1] & b[2] == 0)
                #expect((b[0] | b[1] | b[2]).nonzeroBitCount == output.bins.values.compactMap { $0 }.count)
                #expect(Set(output.send.map(\.template)).count == output.send.count)
            }
        }
    }

    @Test func recordBytesTakeEachVariantsBestSpanAndTheTrustedVariantsFirstBestSpan() throws {
        let group = try FactRouterGroup(templates: ["a", "b"], variants: ["t", "x"], trusted: ["a": "t", "b": "x"],
            cutBytes: ["t": ["a": 1, "b": 1], "x": ["a": 1, "b": 1]],
            curves: FactRouterCurves(tables: ["t": ["a": Array(repeating: 1, count: 256), "b": Array(repeating: 1, count: 256)],
                                              "x": ["a": Array(repeating: 1, count: 256), "b": Array(repeating: 1, count: 256)]],
                                     k: 1, kFloor: 1))
        let record = FactFinderRouter.recordBytes(probabilities: [
            "t": [["a": 0.2, "b": 0.9], ["a": 0.7, "b": 0.1], ["a": 0.7]],
            "x": [["a": 0.95], ["b": 0.4], ["b": 0.4]],
        ], group: group)
        #expect(record.bytes == ["t": ["a": FactSignalQuant.byte(0.7), "b": FactSignalQuant.byte(0.9)],
                                 "x": ["a": FactSignalQuant.byte(0.95), "b": FactSignalQuant.byte(0.4)]])
        // a: the trusted t ties at 0.7 on spans 1 and 2, the first wins; b: x skips span 0, which does not score it.
        #expect(record.trustedSpans == ["a": 1, "b": 1])
        #expect(record.trustedProbabilities == ["a": 0.7, "b": 0.4])
    }
}
