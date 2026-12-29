import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitTestSupport

/// The finder level map (a quality level per kind) against the shared
/// vector `kgf_level_map_v1.json` and the placeholder
/// `kgf_level_map_placeholder.json` (both written by `kgf_level_map_v1.py`).
/// The Rust port reads the same files (`rust/tests/fact_level_map_conformance.rs`).
@Suite struct FactLevelMapConformanceTests {
    static func vector() throws -> [String: Any] { try FactFinderRouterConformanceTests.json("kgf_level_map_v1.json") }

    static func rule(_ raw: Any?) throws -> FactLevelRule {
        let r = try #require(raw as? [String: Any])
        let byte = { (v: Any?) in UInt8((v as! NSNumber).intValue) }
        return FactLevelRule(strong: r["strong"] as! String, tA: byte(r["tA"]), bA: byte(r["bA"]),
                             tB: (r["tB"] as! [String: Any]).mapValues(byte))
    }

    @Test("The vector's map parses to the rules it lists, and passes the router check")
    func theMapParses() throws {
        let v = try Self.vector()
        let map = try FactLevelMap(data: Data((v["map_text"] as! String).utf8))
        let expected = try #require(v["map"] as? [String: [String: Any]])
        #expect(Set(map.kinds.keys) == Set(expected.keys))
        for (kind, levels) in expected {
            #expect(Set(map.kinds[kind]!.keys.map(String.init)) == Set(levels.keys), "\(kind) levels")
            for (level, raw) in levels { #expect(map.kinds[kind]![Int(level)!] == (try Self.rule(raw)), "\(kind) \(level)") }
        }
        try map.validate(against: try FactFinderRouterConformanceTests.config())
    }

    @Test("A malformed map is refused; one naming what the router does not hold (the Jev judge included) is refused at the router check")
    func malformedMapsAreRefused() async throws {
        try await offPool {
            let v = try Self.vector()
            for row in try #require(v["malformed"] as? [[String: String]]) {
                #expect(throws: FactLevelMap.refusal, "\(row["why"]!)") { try FactLevelMap(data: Data(row["text"]!.utf8)) }
            }
            // A byte-order mark before a valid map.
            #expect(throws: FactLevelMap.refusal) { try FactLevelMap(data: Data([0xEF, 0xBB, 0xBF]) + Data((v["map_text"] as! String).utf8)) }
            let config = try FactFinderRouterConformanceTests.config()
            let rows = try #require(v["against_router"] as? [[String: String]])
            #expect(rows.contains { $0["why"]!.contains("Jev") })
            for row in rows {
                let map = try FactLevelMap(data: Data(row["text"]!.utf8))
                #expect(throws: FactLevelMap.refusal, "\(row["why"]!)") { try map.validate(against: config) }
            }
        }
    }

    @Test("A kind takes the rule at its level, else at the next looser level, else its bins cut; the fallback text names each")
    func fallbackPicksTheNextLooserLevel() throws {
        let v = try Self.vector()
        let map = try FactLevelMap(data: Data((v["map_text"] as! String).utf8))
        let config = try FactFinderRouterConformanceTests.config()
        for row in try #require(v["resolutions"] as? [[String: Any]]) {
            let levels = (row["levels"] as! [String: NSNumber]).mapValues(\.intValue)
            let resolution = map.resolve(levels: levels, config: config)
            #expect(resolution.kinds.count == 39)
            for (kind, applied) in row["applied"] as! [String: Any] {
                #expect(resolution.kinds.first { $0.kind == kind }?.applied == (applied as? NSNumber)?.intValue, "\(levels) \(kind)")
            }
            #expect(resolution.fallbackText == row["fallback_text"] as? String, "\(levels)")
        }
    }

    @Test("The rule accepts and refuses at the edges of tA, bA and tB; its strong variant is the trusted one")
    func theRuleAtItsEdges() throws {
        let v = try Self.vector()
        let config = try FactFinderRouterConformanceTests.config()
        for row in try #require(v["edges"] as? [[String: Any]]) {
            let kind = row["kind"] as! String, rule = try Self.rule(row["rule"])
            let group = try config.groups[row["group"] as! String]!.applying(levelRules: [kind: rule])
            #expect(group.trusted[kind] == rule.strong)
            let given = (row["bytes"] as! [String: NSNumber]).mapValues { UInt8($0.intValue) }
            let bytes = Dictionary(uniqueKeysWithValues: group.variants.map { ($0, given[$0] ?? 0) })
            let expected = (row["expected"] as? [NSNumber]).map { ($0[0].intValue, $0[1].intValue) }
            let got = FactFinderRouter.bin(template: kind, bytes: bytes, group: group, mode: .bins)
            #expect(got?.bin == expected?.0 && got?.sort == expected?.1, "\(row["name"]!)")
        }
        // The strong variant's best span is the span read for the kind.
        let rule = FactLevelRule(strong: "factoid_arctic_soft", tA: 1, bA: 0, tB: ["factoid_gliclass_soft": 1])
        let group = try config.groups["factoid"]!.applying(levelRules: ["age": rule])
        let record = FactFinderRouter.recordBytes(probabilities: [
            "factoid_gliclass_soft": [["age": 0.9], ["age": 0.1]], "factoid_arctic_soft": [["age": 0.2], ["age": 0.6]]], group: group)
        #expect(record.trustedSpans["age"] == 1 && record.trustedProbabilities["age"] == 0.6)
        // A rule with no weak variant is "A alone" when bA equals tA; the strong variant is then the trusted one.
        let alone = try config.groups["factoid"]!.applying(levelRules: ["age": FactLevelRule(strong: "factoid_arctic_soft", tA: 7, bA: 7, tB: [:])])
        #expect(alone.trusted["age"] == "factoid_arctic_soft" && alone.levelRules["age"]?.tB.isEmpty == true)
        // A rule the group cannot hold is refused, an empty tB with a backup band (bA below tA) included.
        for bad in [FactLevelRule(strong: "fact_arctic_soft", tA: 1, bA: 0, tB: ["factoid_gliclass_soft": 1]),
                    FactLevelRule(strong: "factoid_arctic_soft", tA: 1, bA: 2, tB: ["factoid_gliclass_soft": 1]),
                    FactLevelRule(strong: "factoid_arctic_soft", tA: 1, bA: 0, tB: [:]),
                    FactLevelRule(strong: "factoid_arctic_soft", tA: 1, bA: 0, tB: ["factoid_arctic_soft": 1])] {
            #expect(throws: FactLevelMap.refusal) { try config.groups["factoid"]!.applying(levelRules: ["age": bad]) }
        }
        #expect(throws: FactLevelMap.refusal) { try config.groups["factoid"]!.applying(levelRules: ["event": rule]) }
    }

    @Test("The placeholder map at the default level, or with every kind asking 95, routes the router fixture exactly as the bins cut")
    func thePlaceholderReproducesTheBinsCut() async throws {
        try await offPool {
            let config = try FactFinderRouterConformanceTests.config()
            let url = TemplateProjectionConformanceTests.conformance.appendingPathComponent("kgf_level_map_placeholder.json")
            let map = try FactLevelMap(data: Data(contentsOf: url))
            try map.validate(against: config)
            let strict = Dictionary(uniqueKeysWithValues: config.groups.values.flatMap(\.templates).map { ($0, 95) })
            for levels in [[:], strict] {
                let resolution = map.resolve(levels: levels, config: config)
                #expect(resolution.kinds.allSatisfy { $0.applied == 90 })
                var checked = 0
                for (name, row, bytes) in try FactFinderRouterConformanceTests.records() {
                    let group = try config.groups[name]!.applying(levelRules: resolution.rules[name] ?? [:])
                    #expect(group.levelRules.count == group.templates.count)
                    let output = FactFinderRouter.route(bytes: bytes, group: group, mode: .bins, ceiling: config.ceiling)
                    let expected = try #require(row["expected"] as? [String: [String: Any]])
                    try FactFinderRouterConformanceTests.check(output, try #require(expected["bins"]), "\(row["record"]!) placeholder")
                    checked += 1
                }
                #expect(checked == 110)
            }
        }
    }

    @Test("The identity difference names only the kinds whose applied rule moved")
    func theAppliedDifference() throws {
        let v = try Self.vector()
        let map = try FactLevelMap(data: Data((v["map_text"] as! String).utf8))
        let config = try FactFinderRouterConformanceTests.config()
        let base = map.resolve(levels: [:], config: config)
        #expect(base.appliedDifference(from: base).isEmpty)
        // 95 falls back to 90 for age: the same rule, so nothing moves.
        #expect(map.resolve(levels: ["age": 95], config: config).appliedDifference(from: base).isEmpty)
        #expect(map.resolve(levels: ["age": 80, "event": 95], config: config).appliedDifference(from: base) == "age=80,event=95")
        #expect(map.resolve(levels: ["age": 75], config: config).appliedDifference(from: base) == "age=bins")
        // No map: every mapped kind (age, and residence's A-alone rule) moves to its bins cut.
        #expect(FactLevelResolution.unmapped(levels: ["age": 80], config: config).appliedDifference(from: base) == "age=bins,residence=bins")
        // Two levels with equal rules are no difference: moving between them re-extracts nothing.
        let equal = try FactLevelMap(data: Data(#"{"schema_version":1,"kinds":{"age":{"90":{"strong":"factoid_arctic_soft","tA":150,"bA":100,"tB":{"factoid_gliclass_soft":120}},"80":{"strong":"factoid_arctic_soft","tA":150,"bA":100,"tB":{"factoid_gliclass_soft":120}}}}}"#.utf8))
        #expect(equal.resolve(levels: ["age": 80], config: config).appliedDifference(from: equal.resolve(levels: [:], config: config)).isEmpty)
    }
}
