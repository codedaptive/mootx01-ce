import Foundation

/// A finder package's `level-map.json` (schema 1): per kind and level, the
/// kind's accept rule. Read as the product needs it: `schema_version` 1;
/// `kinds`, an object of kind → level → rule, where a kind is a
/// `FactRouterID`, a level is one of `FactQualityLevel.levels` written as a
/// string (`"90"`), and a rule is exactly `strong` (a string), `tA`, `bA`
/// (integers 0...255, `bA <= tA`) and `tB` (an object of variant → integer
/// 0...255, never naming `strong`; empty for "A alone", which requires
/// `bA == tA`); and an optional `provenance` of
/// any value, which is not read. Every other key is refused. A kind may list
/// no level (it is then unmapped). Rust: `FactLevelMap` in
/// `rust/src/fact_level_map.rs`; shared vector
/// `Tests/Conformance/kgf_level_map_v1.json`.
public struct FactLevelMap: Sendable, Equatable {
    public static let schemaVersion = 1
    /// The refusal of a map that does not read, parse or validate.
    public static let refusal = FactExtractionError.invalidRequest("invalid finder level map")

    /// Kind → level → its rule.
    public let kinds: [String: [Int: FactLevelRule]]

    /// Parses the map.
    ///
    /// - Throws: `FactLevelMap.refusal` when the text is not well formed for
    ///   both ports (`FactJSONKeys.wellFormed`), repeats a key in an object,
    ///   or breaks a rule of the type's summary.
    public init(data: Data) throws {
        guard FactJSONKeys.wellFormed(data), !FactJSONKeys.hasDuplicate(data),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              Set(root.keys).isSubset(of: ["schema_version", "kinds", "provenance"]),
              FactRouterConfig.integer(root["schema_version"]) == Self.schemaVersion,
              let rawKinds = root["kinds"] as? [String: Any] else { throw Self.refusal }
        var kinds: [String: [Int: FactLevelRule]] = [:]
        for (kind, rawLevels) in rawKinds {
            guard FactRouterID.valid(kind), let rawLevels = rawLevels as? [String: Any] else { throw Self.refusal }
            var levels: [Int: FactLevelRule] = [:]
            for (name, rawRule) in rawLevels {
                // The level is written as its decimal digits only (`"90"`, never `"090"` or `"90.0"`).
                guard let level = FactQualityLevel.levels.first(where: { String($0) == name }),
                      let rule = rawRule as? [String: Any], Set(rule.keys) == ["strong", "tA", "bA", "tB"],
                      let strong = rule["strong"] as? String, FactRouterID.valid(strong),
                      let tA = Self.byte(rule["tA"]), let bA = Self.byte(rule["bA"]), bA <= tA,
                      // An empty tB is "A alone", written with no backup band.
                      let rawWeak = rule["tB"] as? [String: Any], !rawWeak.isEmpty || bA == tA, rawWeak[strong] == nil
                else { throw Self.refusal }
                var tB: [String: UInt8] = [:]
                for (variant, value) in rawWeak {
                    guard FactRouterID.valid(variant), let byte = Self.byte(value) else { throw Self.refusal }
                    tB[variant] = byte
                }
                levels[level] = FactLevelRule(strong: strong, tA: tA, bA: bA, tB: tB)
            }
            kinds[kind] = levels
        }
        self.kinds = kinds
    }

    /// A JSON integer in 0...255, else nil.
    private static func byte(_ value: Any?) -> UInt8? {
        guard let integer = FactRouterConfig.integer(value), (0...255).contains(integer) else { return nil }
        return UInt8(integer)
    }

    /// Checks the map against the package's router: every kind is a template
    /// of some group (exactly one: `FactRouterConfig` refuses a template in
    /// two groups), and every rule names variants of that group (so a rule
    /// can only name a finder variant: the Jev judge is never a finder).
    ///
    /// - Throws: `FactLevelMap.refusal`.
    public func validate(against config: FactRouterConfig) throws {
        for (kind, levels) in kinds {
            guard let group = config.groups.values.first(where: { $0.trusted[kind] != nil }) else { throw Self.refusal }
            for rule in levels.values {
                guard group.variants.contains(rule.strong), rule.tB.keys.allSatisfy(group.variants.contains)
                else { throw Self.refusal }
            }
        }
    }

    /// Each template's rule at the level `levels` asks for (the default level
    /// for a kind it does not name): the rule at that level, else at the next
    /// looser level that has one, else none (the kind keeps its bins cut).
    /// Only looser levels are searched. A level outside
    /// `FactQualityLevel.levels` is read as the default.
    public func resolve(levels: [String: Int], config: FactRouterConfig) -> FactLevelResolution {
        FactLevelResolution.resolve(map: self, levels: levels, config: config)
    }
}
