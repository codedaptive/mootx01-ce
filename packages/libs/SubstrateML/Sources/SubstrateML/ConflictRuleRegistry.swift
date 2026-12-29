// ConflictRuleRegistry.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

/// Dimension-keyed rule registry. A dimension with no registered rule has
/// no rule: `rule(forDimension:)` returns nil, which is the spec's
/// `UnknownRule` case (SUBSTRATEML_SPEC §5.27, Registered dimensions). nil
/// never proves a contradiction.
public struct ConflictRuleRegistry: Sendable {
    /// Sentinel `ruleID` string (`dim.unknown`) for a signature whose
    /// dimension has no registered rule. No registry lookup returns it;
    /// a missing rule is nil.
    public static let unknownRuleID = "dim.unknown"

    private let byDimension: [String: ConflictRule]

    public init(rules: [ConflictRule]) {
        var map: [String: ConflictRule] = [:]
        for rule in rules {
            map[ConflictNormalize.dimensionKey(rule.dimension)] = rule
            for alias in rule.aliases {
                map[ConflictNormalize.dimensionKey(alias)] = rule
            }
        }
        self.byDimension = map
    }

    /// The registered rule for `dimension`, or nil when none is registered
    /// (the spec's `UnknownRule` case). nil never proves a contradiction.
    public func rule(forDimension dimension: String) -> ConflictRule? {
        byDimension[ConflictNormalize.dimensionKey(dimension)]
    }

    /// The v0.1 registry (SUBSTRATEML_SPEC §5.27, Registered dimensions):
    /// the four planted enum dimensions and
    /// the two meeting-decision dimensions.
    public static let v01: ConflictRuleRegistry = {
        func enumRule(_ ruleID: String, _ dimension: String, _ members: [String]) -> ConflictRule {
            let canon = Set(members.map(ConflictNormalize.enumToken))
            return ConflictRule(
                ruleID: ruleID, version: 1, dimension: dimension,
                cardinality: .single
            ) { raw in
                let token = ConflictNormalize.enumToken(raw)
                guard canon.contains(token) else { return nil }
                return .enumToken(ruleID: ruleID, token: token)
            }
        }
        return ConflictRuleRegistry(rules: [
            enumRule("dim.person.employer", "employer",
                     ["Acme Robotics", "Northwind Analytics", "Beta Corp",
                      "Vireo Systems", "Halcyon Labs"]),
            enumRule("dim.person.city", "city",
                     ["Lisbon", "Toronto", "Osaka", "Nairobi", "Reykjavik"]),
            enumRule("dim.person.role", "role",
                     ["staff engineer", "engineering manager",
                      "principal architect", "director of platform",
                      "technical lead"]),
            enumRule("dim.person.primary_language", "primary language",
                     ["Swift", "Rust", "Elixir", "OCaml", "Zig"]),
            ConflictRule(
                ruleID: "dim.decision.launch_date", version: 1,
                dimension: "decision:launch_date", cardinality: .single,
                normalize: { ConflictNormalize.isoDate($0).map {
                    .date(year: $0.0, month: $0.1, day: $0.2) } }),
            ConflictRule(
                ruleID: "dim.decision.budget_ceiling", version: 1,
                dimension: "decision:budget_ceiling", cardinality: .single,
                normalize: { ConflictNormalize.usdDecimal($0) }),
        ])
    }()
}
