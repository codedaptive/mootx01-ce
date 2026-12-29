import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitTestSupport

extension FactFinderRouterConformanceTests {
    // Mode-resolution variants do not depend on group count, so keep one complete
    // group; the shipped config is still parsed whole once below (S-368).
    static func oneGroupRoot() throws -> [String: Any] {
        var root = try Self.json("kgf_router_config_v2.json")
        let groups = try #require(root["groups"] as? [String: [String: Any]])
        root["groups"] = ["fact": try #require(groups["fact"])]
        return root
    }

    @Test func theDefaultModeIsBins() async throws {
        try await offPool {
            #expect(try Self.config().mode == .bins)
            var root = try Self.oneGroupRoot()
            root.removeValue(forKey: "threshold_mode")
            let unstated = try FactRouterConfig(data: JSONSerialization.data(withJSONObject: root))
            #expect(unstated.mode == .bins)
            root["threshold_mode"] = "curves"
            #expect(try FactRouterConfig(data: JSONSerialization.data(withJSONObject: root)).mode == .curves)
            root["threshold_mode"] = "learned"
            #expect(throws: FactExtractionError.invalidRequest("invalid finder router")) {
                try FactRouterConfig(data: JSONSerialization.data(withJSONObject: root))
            }
        }
    }

    @Test("The threshold mode resolves setting, then package, then bins, and reports where it came from")
    func theSettingOverridesThePackageMode() async throws {
        try await offPool {
            var root = try Self.oneGroupRoot()
            root.removeValue(forKey: "threshold_mode")
            let parse = { (root: [String: Any], setting: FactRouterThresholdMode?) in
                try FactRouterConfig(data: JSONSerialization.data(withJSONObject: root), thresholdMode: setting)
            }
            // Neither states one: bins, by default.
            let unstated = try parse(root, nil)
            #expect((unstated.mode, unstated.modeSource, unstated.packageMode) == (.bins, .default, .bins))
            // The package's own applies when there is no setting.
            root["threshold_mode"] = "curves"
            let package = try parse(root, nil)
            #expect((package.mode, package.modeSource, package.packageMode) == (.curves, .package, .curves))
            // The setting overrides the package in both directions, and over an unstated package.
            let toBins = try parse(root, .bins)
            #expect((toBins.mode, toBins.modeSource, toBins.packageMode) == (.bins, .setting, .curves))
            root["threshold_mode"] = "bins"
            let toCurves = try parse(root, .curves)
            #expect((toCurves.mode, toCurves.modeSource, toCurves.packageMode) == (.curves, .setting, .bins))
            root.removeValue(forKey: "threshold_mode")
            let overUnstated = try parse(root, .curves)
            #expect((overUnstated.mode, overUnstated.modeSource, overUnstated.packageMode) == (.curves, .setting, .bins))
            // The routing groups are the package's whatever the mode.
            #expect(toCurves.groups == unstated.groups && toBins.groups == unstated.groups)
        }
    }

    @Test("The curves mode without a group's curves parameters is refused naming the key; bins does not need them")
    func curvesWithoutItsParametersIsRefused() throws {
        var root = try Self.json("kgf_router_config_v2.json")
        var groups = try #require(root["groups"] as? [String: [String: Any]])
        groups["factoid"]?.removeValue(forKey: "curves")
        root["groups"] = groups
        let data = try JSONSerialization.data(withJSONObject: root)
        let refusal = FactExtractionError.invalidRequest("finder router curves mode needs groups.factoid.curves")
        // Selected by the setting, or by the package with no setting: refused, never routed as bins.
        #expect(throws: refusal) { try FactRouterConfig(data: data, thresholdMode: .curves) }
        root["threshold_mode"] = "curves"
        let packageCurves = try JSONSerialization.data(withJSONObject: root)
        #expect(throws: refusal) { try FactRouterConfig(data: packageCurves) }
        // The bins mode reads cut bytes only, so the same package loads in bins, from either source.
        let bins = try FactRouterConfig(data: packageCurves, thresholdMode: .bins)
        #expect(bins.mode == .bins && bins.groups["factoid"]?.curves == nil && bins.groups["fact"]?.curves != nil)
        #expect(try FactRouterConfig(data: data).groups["factoid"]?.curves == nil)
        // Present but malformed is the malformed-config refusal, whatever the mode.
        groups["factoid"]?["curves"] = ["K": 330, "KF": 330]
        root["groups"] = groups
        let malformed = try JSONSerialization.data(withJSONObject: root)
        #expect(throws: FactExtractionError.invalidRequest("invalid finder router")) {
            try FactRouterConfig(data: malformed, thresholdMode: .bins)
        }
        // Both groups without curves: the first in name order is named.
        groups["fact"]?.removeValue(forKey: "curves")
        groups["factoid"]?.removeValue(forKey: "curves")
        root["groups"] = groups
        let neither = try JSONSerialization.data(withJSONObject: root)
        #expect(throws: FactExtractionError.invalidRequest("finder router curves mode needs groups.fact.curves")) {
            try FactRouterConfig(data: neither)
        }
    }

    /// Rust: `a_template_in_two_groups_is_refused`.
    @Test("A router config that lists one template in two groups is refused, in either mode")
    func aTemplateInTwoGroupsIsRefused() throws {
        var root = try Self.json("kgf_router_config_v2.json")
        var groups = try #require(root["groups"] as? [String: [String: Any]])
        // The fact group also lists the factoid template `age`, valid as a group on its own.
        var fact = try #require(groups["fact"])
        let variants = try #require(fact["variants"] as? [[String: Any]]).map { $0["id"] as! String }
        fact["templates"] = ((fact["templates"] as! [String]) + ["age"]).sorted()
        var trusted = fact["trusted"] as! [String: String]
        trusted["age"] = variants[0]
        fact["trusted"] = trusted
        var cut = fact["cut"] as! [String: [String: Any]]
        var curves = fact["curves"] as! [String: Any]
        var tables = curves["L_table"] as! [String: [String: Any]]
        for variant in variants {
            cut[variant]!["age"] = ["p": 0.5, "byte": 128]
            tables[variant]!["age"] = Array(0...255)
        }
        fact["cut"] = cut; curves["L_table"] = tables; fact["curves"] = curves
        groups["fact"] = fact
        root["groups"] = groups
        let data = try JSONSerialization.data(withJSONObject: root)
        let group = try FactRouterGroup(templates: fact["templates"] as! [String], variants: variants, trusted: trusted,
                                        cutBytes: cut.mapValues { $0.mapValues { UInt8((($0 as! [String: Any])["byte"] as! NSNumber).intValue) } },
                                        curves: nil)
        #expect(group.templates.contains("age"))
        for mode in FactRouterThresholdMode.allCases {
            #expect(throws: FactExtractionError.invalidRequest("invalid finder router")) {
                try FactRouterConfig(data: data, thresholdMode: mode)
            }
        }
    }
}
