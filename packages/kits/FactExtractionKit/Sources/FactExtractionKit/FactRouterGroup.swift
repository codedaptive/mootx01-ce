import Foundation

/// One template group's router (one per finder: `fact`, `factoid`), as the
/// selector package's `router_config.json` states it. Every number is an
/// integer, so both ports decide bit for bit.
public struct FactRouterGroup: Sendable, Equatable {
    /// The group's templates in name order; a template's index here is its bit
    /// in the routed bitmaps and breaks ties in the send order.
    public let templates: [String]
    /// The group's finder variants by id (`fact_gliclass_plain`, ...), in the
    /// config's order.
    public let variants: [String]
    /// Template → the variant trusted for it; every other variant is one of
    /// its alternatives.
    public let trusted: [String: String]
    /// bins mode: variant → template → cut byte; a vote passes at byte >= cut.
    public let cutBytes: [String: [String: UInt8]]
    /// curves mode's parameters, or nil when the config gives the group none
    /// (it can then route in bins mode only).
    public let curves: FactRouterCurves?
    /// bins mode: template → the level map's rule at the estate's quality
    /// level (`FactLevelRule`), which replaces the template's bins cut; a
    /// template without one keeps its cut. Empty as the config gives the
    /// group; `applying(levelRules:)` sets it. Curves mode never reads it.
    public let levelRules: [String: FactLevelRule]

    /// A group from its parts, validated: templates strictly sorted and
    /// non-empty, at least one variant (a group of one has no alternatives, so
    /// it routes bin 2 only), distinct; every template trusts a listed variant; a cut byte for every
    /// (variant, template); when `curves` is given, a 256-entry non-decreasing
    /// table for every (variant, template) and `k` and `kFloor` in 1...65535;
    /// at most 63 templates; every template and variant a `FactRouterID`.
    ///
    /// - Throws: `FactExtractionError.invalidRequest("invalid finder router")`.
    public init(templates: [String], variants: [String], trusted: [String: String],
                cutBytes: [String: [String: UInt8]], curves: FactRouterCurves?) throws {
        let refusal = FactExtractionError.invalidRequest("invalid finder router")
        // At most 63 templates, so every template index is a bit of the Int64 bitmaps below the sign bit.
        guard !templates.isEmpty, templates.count <= 63, templates.allSatisfy(FactRouterID.valid),
              variants.allSatisfy(FactRouterID.valid), zip(templates, templates.dropFirst()).allSatisfy({ $0 < $1 }),
              !variants.isEmpty, Set(variants).count == variants.count,
              Set(trusted.keys) == Set(templates), trusted.values.allSatisfy(variants.contains),
              Set(cutBytes.keys) == Set(variants), cutBytes.values.allSatisfy({ Set($0.keys) == Set(templates) })
        else { throw refusal }
        if let curves {
            guard Set(curves.tables.keys) == Set(variants),
                  curves.tables.values.allSatisfy({ byTemplate in
                      Set(byTemplate.keys) == Set(templates) && byTemplate.values.allSatisfy { table in
                          table.count == 256 && zip(table, table.dropFirst()).allSatisfy { $0 <= $1 }
                      }
                  }),
                  (1...65535).contains(curves.k), (1...65535).contains(curves.kFloor)
            else { throw refusal }
        }
        self.templates = templates; self.variants = variants; self.trusted = trusted
        self.cutBytes = cutBytes; self.curves = curves; self.levelRules = [:]
    }

    private init(_ group: FactRouterGroup, trusted: [String: String], levelRules: [String: FactLevelRule]) {
        templates = group.templates; variants = group.variants; self.trusted = trusted
        cutBytes = group.cutBytes; curves = group.curves; self.levelRules = levelRules
    }

    /// This group routing each template of `levelRules` by its rule in bins
    /// mode, with the rule's strong variant as the template's trusted variant
    /// (its best span and probability make the entry). Called on the group as
    /// the config gives it (`FactRouterConfig.groups`), which holds no rules.
    ///
    /// - Throws: `FactLevelMap.refusal` when a template is not the group's, or
    ///   a rule names a variant outside the group, names its strong variant
    ///   as weak, has `bA > tA`, or names no weak variant with `bA < tA` (an
    ///   empty `tB` is "A alone" and has no backup band).
    public func applying(levelRules: [String: FactLevelRule]) throws -> FactRouterGroup {
        var trusted = self.trusted
        for (template, rule) in levelRules {
            guard trusted[template] != nil, variants.contains(rule.strong), !rule.tB.isEmpty || rule.bA == rule.tA,
                  rule.tB[rule.strong] == nil,
                  rule.tB.keys.allSatisfy(variants.contains), rule.bA <= rule.tA else { throw FactLevelMap.refusal }
            trusted[template] = rule.strong
        }
        return FactRouterGroup(self, trusted: trusted, levelRules: levelRules)
    }
}
