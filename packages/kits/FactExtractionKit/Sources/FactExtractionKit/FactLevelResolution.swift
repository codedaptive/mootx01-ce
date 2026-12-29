import Foundation

/// Where each kind's rule came from for one estate's levels: the level asked
/// for and the level applied, nil when no level at or looser than the one
/// asked for maps the kind (its bins cut stays). Rust: `FactLevelResolution`.
public struct FactLevelResolution: Sendable, Equatable {
    /// One kind's resolution.
    public struct Kind: Sendable, Equatable {
        public let kind: String
        public let requested: Int
        public let applied: Int?
        public init(kind: String, requested: Int, applied: Int?) {
            self.kind = kind; self.requested = requested; self.applied = applied
        }
    }

    /// Every template of every group, in name order.
    public let kinds: [Kind]
    /// Group → template → the rule applied; a template not here keeps its
    /// bins cut.
    public let rules: [String: [String: FactLevelRule]]

    /// The kinds whose applied level is not the one asked for: a looser level,
    /// or none.
    public var fallbacks: [Kind] { kinds.filter { $0.applied != $0.requested } }

    /// The fallbacks as the log and the status read print them, in name
    /// order: `<kind> <asked> -> <applied>` or `<kind> <asked> -> bins cut`,
    /// joined by `, `; `none` when there is none.
    public var fallbackText: String {
        let parts = fallbacks.map { "\($0.kind) \($0.requested) -> " + ($0.applied.map(String.init) ?? "bins cut") }
        return parts.isEmpty ? "none" : parts.joined(separator: ", ")
    }

    /// Each kind and the level applied, `<kind>=<level>` or `<kind>=bins`,
    /// for the kinds whose applied rule differs from `other`'s (a rule, or
    /// none: the bins cut), in name order; empty when the two apply the same
    /// rules. Two levels with equal rules are no difference, so moving
    /// between them re-extracts nothing. The selected extractor folds this
    /// against the default levels' resolution into its execution identity.
    public func appliedDifference(from other: FactLevelResolution) -> String {
        let theirs = other.appliedRules
        return appliedRules.filter { kind, rule in theirs[kind] != .some(rule) }
            .map(\.key).sorted()
            .map { kind in "\(kind)=" + (kinds.first { $0.kind == kind }?.applied.map(String.init) ?? "bins") }
            .joined(separator: ",")
    }

    /// Kind → the rule applied, nil for the bins cut, over every group (a
    /// template is in exactly one group: `FactRouterConfig` refuses it in two).
    var appliedRules: [String: FactLevelRule?] {
        var out: [String: FactLevelRule?] = [:]
        for kind in kinds {
            out[kind.kind] = .some(rules.values.lazy.compactMap { $0[kind.kind] }.first)
        }
        return out
    }

    /// No map: every kind of `config` asked at its level and none applied.
    public static func unmapped(levels: [String: Int], config: FactRouterConfig) -> FactLevelResolution {
        resolve(map: nil, levels: levels, config: config)
    }

    static func resolve(map: FactLevelMap?, levels: [String: Int], config: FactRouterConfig) -> FactLevelResolution {
        var kinds: [Kind] = [], rules: [String: [String: FactLevelRule]] = [:]
        for (name, group) in config.groups.sorted(by: { $0.key < $1.key }) {
            for template in group.templates {
                let asked = levels[template].flatMap { FactQualityLevel.levels.contains($0) ? $0 : nil }
                    ?? FactQualityLevel.defaultLevel
                let byLevel = map?.kinds[template] ?? [:]
                let applied = FactQualityLevel.levels.drop(while: { $0 != asked }).first { byLevel[$0] != nil }
                if let applied { rules[name, default: [:]][template] = byLevel[applied] }
                kinds.append(Kind(kind: template, requested: asked, applied: applied))
            }
        }
        return FactLevelResolution(kinds: kinds.sorted { $0.kind < $1.kind }, rules: rules)
    }
}
