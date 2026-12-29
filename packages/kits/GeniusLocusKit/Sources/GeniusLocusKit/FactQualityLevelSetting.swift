// FactQualityLevelSetting.swift — GeniusLocusKit
//
// The per-kind fact quality levels (the table: EstatePreferenceTable.swift).
//
// Beside the closed rows, a keyed family: `fact_extraction.level.<kind>`, one
// row per fact kind the user set, holding its quality level (95, 90, 85, 80 or
// 75; an absent row is 90). `FactQualityLevelSetting` names the kinds and the
// levels; `setQualityLevel` is the only writer and refuses anything else.

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - The per-kind quality levels

/// The per-fact-kind quality level setting: a Jev confidence level per fact
/// kind, stored as one `fact_extraction.level.<kind>` row per kind set.
public enum FactQualityLevelSetting {
    /// The row key prefix; the kind follows it.
    public static let keyPrefix = "fact_extraction.level."
    /// The levels, strictest first. EstatePreferenceTableTests+QualityLevels.swift
    /// pins these literals and default 90, and pins the kinds to
    /// FactExtractionKit's kgf_router_config_v2.json. That kit's own list is
    /// `FactQualityLevel.levels` (FactQualityLevel.swift); this list does not
    /// read it.
    public static let levels = [95, 90, 85, 80, 75]
    /// A kind's level while its row is absent.
    public static let defaultLevel = 90
    /// The fact kinds a level can be set for: the finder templates of the
    /// shipped router (`kgf_router_config_v2.json`, 19 `fact` and 20 `factoid`
    /// templates), in name order. Kept here rather than read from the
    /// installed package so a level can be set before a package is installed
    /// and from surfaces that cannot see it; a test pins it to the router
    /// config's templates. A package kind outside the list routes at the
    /// default level.
    public static let kinds = [
        "age", "assignment", "assistant_info", "attribute", "birthday", "characteristic", "commitment",
        "configuration", "confirmation", "contact", "correction", "decision", "education", "event", "health",
        "identifier", "issue", "item_state", "marital_status", "metric", "name_link", "occupation", "origin",
        "physical", "possession", "preference", "procedure", "project_status", "purchase", "rationale",
        "relationship", "residence", "routine", "rule_policy", "schedule", "terms", "tool_behavior", "work_event",
        "work_location",
    ]

    /// The row key of `kind`.
    public static func key(_ kind: String) -> String { keyPrefix + kind }

    /// The level `text` names, written as its decimal digits, or nil.
    public static func level(named text: String) -> Int? { levels.first { String($0) == text } }
}
