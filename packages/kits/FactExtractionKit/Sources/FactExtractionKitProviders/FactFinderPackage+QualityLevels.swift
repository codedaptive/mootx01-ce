import FactExtractionKit

extension FactFinderPackage {
    /// The log and status text of the quality levels in force: `no level map
    /// (every kind keeps its bins cut)`, `not applied (curves mode)`, or
    /// `fallback <FactLevelResolution.fallbackText>`. Rust:
    /// `FactFinderPackage::quality_level_report`.
    public var qualityLevelReport: String {
        Self.qualityLevelReport(levelMap: levelMap, mode: router.mode, resolution: qualityLevels)
    }

    /// The text `qualityLevelReport` prints for a map, a mode and a resolution;
    /// the status read calls it without loading the members.
    public static func qualityLevelReport(levelMap: FactLevelMap?, mode: FactRouterThresholdMode,
                                          resolution: FactLevelResolution) -> String {
        guard levelMap != nil else { return "no level map (every kind keeps its bins cut)" }
        guard mode == .bins else { return "not applied (curves mode)" }
        return "fallback " + resolution.fallbackText
    }

    /// The kinds whose applied rule differs from the default levels', as
    /// `FactLevelResolution.appliedDifference` gives them; empty when the
    /// estate's levels route as the defaults do (or in curves mode). The
    /// selected extractor appends it to its execution identity.
    public var qualityLevelIdentity: String {
        router.mode == .bins ? qualityLevels.appliedDifference(from: defaultQualityLevels) : ""
    }

    /// The resolution of `levels` over `levelMap`, or every kind unmapped
    /// when there is no map.
    static func resolution(_ levelMap: FactLevelMap?, levels: [String: Int],
                                   router: FactRouterConfig) -> FactLevelResolution {
        levelMap?.resolve(levels: levels, config: router) ?? FactLevelResolution.unmapped(levels: levels, config: router)
    }

    /// The finders with each router the config's group carrying the
    /// resolution's rules, in bins mode; the config's group in curves mode.
    static func routed(_ finders: [Finder], _ resolution: FactLevelResolution,
                               router: FactRouterConfig) throws -> [Finder] {
        try finders.map { finder in
            let group = router.groups[finder.name]!
            let rules = router.mode == .bins ? resolution.rules[finder.name] ?? [:] : [:]
            return Finder(name: finder.name, labels: finder.labels, labelTexts: finder.labelTexts, variants: finder.variants,
                          router: try group.applying(levelRules: rules))
        }
    }
}
