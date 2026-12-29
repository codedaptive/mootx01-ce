import Foundation

/// The selector package's `router_config.json` (contract C16 v3): the file
/// project 2 exports as `router-config-v2.json`, read as the product needs it.
/// Fields read: `schema_version` 1; `threshold_mode` (`bins` or `curves`,
/// `bins` when absent); `ceiling` (an integer, at least 1); and per group in
/// `groups` its `variants` (`id`, `model` `gliclass` or `arctic`),
/// `templates`, `trusted`, `cut` (variant → template → `byte`) and, optional,
/// `curves` (`K`, `KF`, `L_table`: variant → template → 256 integers), which
/// the curves mode requires of every group. Every other field (the
/// probabilities, the logistic curve parameters, the seed runs, notes) is
/// provenance and is not read. The Rust twin is `FactRouterConfig` in
/// `rust/src/fact_router.rs`.
public struct FactRouterConfig: Sendable, Equatable {
    /// The effective threshold mode: the setting when given, else the
    /// package's own (`packageMode`).
    public let mode: FactRouterThresholdMode
    /// Where `mode` came from.
    public let modeSource: FactSettingSource
    /// The mode the package alone gives: its `threshold_mode`, `bins` when it
    /// states none. A selected extractor folds `mode` into its execution
    /// identity only when it differs from this, so an estate whose setting
    /// changes nothing never re-extracts.
    public let packageMode: FactRouterThresholdMode
    public let ceiling: Int
    /// Group name → its router.
    public let groups: [String: FactRouterGroup]
    /// Variant id → its model kind (`gliclass` or `arctic`), over every group.
    public let variantModels: [String: String]

    /// Parses and validates the config, with the estate's threshold-mode
    /// setting (`fact_extraction.threshold_mode`) when it has one.
    ///
    /// The effective mode is `thresholdMode` when given, else the config's
    /// `threshold_mode`, else `bins`. The curves mode needs every group's
    /// `curves`; it is never replaced by bins.
    ///
    /// - Throws: `FactExtractionError.invalidRequest("invalid finder router")`
    ///   when the text is not well formed for both ports (`FactJSONKeys.wellFormed`),
    ///   the JSON is malformed or repeats a key in an object
    ///   (`FactJSONKeys`), a field is missing or out of range (a `curves`
    ///   object that is present but malformed included), a group name is not
    ///   a `FactRouterID`, a variant id repeats across groups, a template is
    ///   listed in two groups, or a group fails `FactRouterGroup`'s rules; and
    ///   `invalidRequest("finder router curves mode needs groups.<group>.curves")`,
    ///   naming the first such group in name order, when the effective mode is
    ///   curves and that group has no `curves`.
    public init(data: Data, thresholdMode setting: FactRouterThresholdMode? = nil) throws {
        let refusal = FactExtractionError.invalidRequest("invalid finder router")
        guard FactJSONKeys.wellFormed(data), !FactJSONKeys.hasDuplicate(data),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              Self.integer(root["schema_version"]) == 1,
              let ceiling = Self.integer(root["ceiling"]), ceiling >= 1,
              let rawGroups = root["groups"] as? [String: Any], !rawGroups.isEmpty else { throw refusal }
        let modeName = root["threshold_mode"] == nil ? "bins" : root["threshold_mode"] as? String
        guard let modeName, let packageMode = FactRouterThresholdMode(rawValue: modeName) else { throw refusal }
        let mode = setting ?? packageMode
        var groups: [String: FactRouterGroup] = [:], models: [String: String] = [:]
        for (name, rawGroup) in rawGroups.sorted(by: { $0.key < $1.key }) {
            guard FactRouterID.valid(name), let g = rawGroup as? [String: Any], let rawVariants = g["variants"] as? [[String: Any]],
                  let templates = g["templates"] as? [String], let trusted = g["trusted"] as? [String: String],
                  let rawCuts = g["cut"] as? [String: [String: Any]] else { throw refusal }
            var variants: [String] = []
            for variant in rawVariants {
                guard let id = variant["id"] as? String, let model = variant["model"] as? String,
                      model == "gliclass" || model == "arctic", models[id] == nil else { throw refusal }
                variants.append(id); models[id] = model
            }
            let cutBytes = try rawCuts.mapValues { byTemplate in
                try byTemplate.mapValues { cut -> UInt8 in
                    guard let byte = Self.integer((cut as? [String: Any])?["byte"]), (0...255).contains(byte) else { throw refusal }
                    return UInt8(byte)
                }
            }
            var curves: FactRouterCurves?
            if let rawCurves = g["curves"] {
                guard let c = rawCurves as? [String: Any], let k = Self.integer(c["K"]), let kFloor = Self.integer(c["KF"]),
                      let rawTables = c["L_table"] as? [String: [String: Any]] else { throw refusal }
                let tables = try rawTables.mapValues { byTemplate in
                    try byTemplate.mapValues { raw -> [UInt16] in
                        guard let values = raw as? [Any] else { throw refusal }
                        return try values.map { value in
                            guard let v = Self.integer(value), (0...65535).contains(v) else { throw refusal }
                            return UInt16(v)
                        }
                    }
                }
                curves = FactRouterCurves(tables: tables, k: k, kFloor: kFloor)
            }
            groups[name] = try FactRouterGroup(templates: templates, variants: variants, trusted: trusted,
                                               cutBytes: cutBytes, curves: curves)
        }
        // A template belongs to one group: its level rule, its trusted variant and its fact kind are then
        // one each. Checked after every group validated, so a malformed group is refused as such first.
        let listed = groups.values.flatMap(\.templates)
        guard Set(listed).count == listed.count else { throw refusal }
        // Checked after every group validated, so a malformed config is refused as such first; groups
        // are visited in name order, so both ports name the same group.
        if mode == .curves, let bare = groups.keys.sorted().first(where: { groups[$0]?.curves == nil }) {
            throw FactExtractionError.invalidRequest("finder router curves mode needs groups.\(bare).curves")
        }
        self.mode = mode; self.packageMode = packageMode
        self.modeSource = setting != nil ? .setting : (root["threshold_mode"] != nil ? .package : .default)
        self.ceiling = ceiling; self.groups = groups; self.variantModels = models
    }

    /// A JSON integer (an `NSNumber` holding a whole number that is not a
    /// Bool) of magnitude below `integerLimit`, else nil. Rust:
    /// `json_integer`, with the same limit.
    static func integer(_ value: Any?) -> Int? {
        guard let number = value as? NSNumber, CFGetTypeID(number) != CFBooleanGetTypeID() else { return nil }
        let double = number.doubleValue
        guard double.isFinite, double == double.rounded(), abs(double) < integerLimit else { return nil }
        return Int(double)
    }
    /// 9·10^15, below 2^53, so every integer under it is exact as a Double
    /// (JSONSerialization may hand a whole number over as one).
    static let integerLimit: Double = 9e15
}
