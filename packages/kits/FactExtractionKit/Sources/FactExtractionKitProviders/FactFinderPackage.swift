import FactExtractionKit
import Foundation

/// A `kgf-finders-v2` package (contract C4 v3): the finder router's members
/// and its config. `fact_extraction.selector_package` names its directory,
/// which holds:
/// - `selector_manifest.json`: `schema_version` 3, `architecture`
///   `kgf-finders-v2`, `template_sha256`, `template_files_sha256`,
///   `template_identity_format`, `router_config_sha256`, optional
///   `level_map_sha256`, `finder_loop_sha256`, `diagnostic_only` and
///   `span_budget` (absent: 510),
///   and `finders` with exactly
///   `factoid` and `fact`, each
///   carrying `labels` (canonical order), `label_texts` and `variants`
///   (variant id → its seed members' directory names, in seed order);
/// - `router_config.json`: project 2's router config (`FactRouterConfig`);
/// - `level-map.json`, present exactly when the manifest pins it by
///   `level_map_sha256`: per fact kind and quality level, the accept rule
///   that replaces the kind's bins cut (`FactLevelMap`). A package without
///   one maps no kind, so every kind keeps its bins cut;
/// - `finder_loop.json`, read only when the manifest pins it by
///   `finder_loop_sha256`: the finder loop's parameters
///   (`FactFinderLoopParameters`). Unlike the level map, an unpinned file is
///   ignored, not refused, so a package without the pin loads as before
///   (`finderLoop` nil). Nothing in the product runs the loop yet;
/// - `templates/`: the flattened v4 library, under the 1a identity rule;
/// - `vocab.txt`: the Arctic vocabulary for the span split;
/// - one subdirectory per seed member (`GliclassMemberManifest`,
///   `ArcticMemberManifest`), the kind its variant's `model` in the config.
///
/// Refusals, first failure wins, each naming its family in the reason:
/// 1. "invalid finder package manifest": unreadable, not well formed for
///    both parsers (`FactJSONKeys.wellFormed`, checked before the decoder), a
///    key repeated in an object, `schema_version` not 3,
///    another `architecture`, `diagnostic_only` true, or finders other than
///    exactly `factoid` and `fact`, or `span_budget` not an integer in 1...2046;
/// 2. the template identity ("selector template …"), then the library's own
///    validation;
/// 3. "invalid finder router": `router_config.json` unreadable, its SHA-256
///    not `router_config_sha256`, invalid (`FactRouterConfig`), or its groups
///    not exactly the two finders; then "invalid finder level map":
///    `level-map.json` present without a pin, pinned but unreadable or not
///    matching `level_map_sha256`, or invalid (`FactLevelMap`, checked against
///    the router config, so it names only finder variants); then, when
///    `finder_loop_sha256` is there, "invalid finder loop parameters":
///    `finder_loop.json` unreadable or not matching the pin, else the
///    parameters' own refusal ("invalid finder loop parameters: …");
/// 4. per finder in name order (`fact`, then `factoid`): "invalid finder
///    labels"; "finder labels differ from
///    templates" (the labels are not exactly the library's templates of the
///    finder's shape); "invalid finder router" (the router group's templates
///    are not the labels); "invalid finder members" (variant ids other than
///    the router group's, a variant with no seed, a directory name that is
///    not a `FactRouterID`, repeats, or exists as a link, which resolves
///    elsewhere than the package's own child of that name); then each seed
///    member in variant and seed order, "invalid GLiClass finder member"
///    or "invalid Arctic finder member" (manifest invalid, or
///    its categories labels not the finder's, or its largest graph smaller
///    than `span_budget` + 2).
///
/// The Rust twin is `FactFinderPackage` in `rust-providers/src/fact_finders.rs`;
/// the shared vector is `Tests/Conformance/kgf_finders_v2.json`, section
/// `package`. Member files are hash-checked through each member's runtime
/// descriptor, which the activation builds over every file the member holds.
public struct FactFinderPackage: Sendable {
    public static let architectureName = "kgf-finders-v2"
    /// The two finders by name; each holds the templates of that shape.
    public static let finderNames = ["fact", "factoid"]

    public let directory: URL
    public let templateSHA256: String
    /// SHA-256 of `selector_manifest.json` (which pins `router_config.json`)
    /// and of `vocab.txt`: the router and the split live there, so the
    /// activation folds both into its identity.
    public let manifestSHA256: String
    public let vocabSHA256: String
    /// The content-token budget for the Arctic span split, in 1...2046.
    public let spanBudget: Int
    /// The verified flattened library.
    public let library: FactTemplateLibrary
    /// In name order: `fact`, then `factoid`.
    public let finders: [Finder]
    /// The effective threshold mode (with its source) and the ceiling; its
    /// groups are the config's, without level rules.
    public let router: FactRouterConfig
    /// The package's level map; nil when it ships none.
    public let levelMap: FactLevelMap?
    /// The finder loop's parameters from the pinned `finder_loop.json`; nil
    /// when the manifest pins none. The loop's window, budget and N are read
    /// from here (S-113 (5)).
    public let finderLoop: FactFinderLoopParameters?
    /// The quality levels routed: each kind's asked and applied level. In
    /// bins mode the finders' routers carry the applied rules; curves mode
    /// applies none.
    public let qualityLevels: FactLevelResolution
    /// The resolution at the default level for every kind, which the
    /// execution identity compares `qualityLevels` against.
    public let defaultQualityLevels: FactLevelResolution

    /// Every seed member, one per selector pass: finders in name order,
    /// variants in config order, seeds in manifest order.
    public var members: [Member] {
        finders.flatMap { finder in finder.variants.flatMap { variant in variant.seeds.map { Member(finder: finder, variant: variant, seed: $0) } } }
    }

    private init(_ package: FactFinderPackage, finders: [Finder], qualityLevels: FactLevelResolution) {
        directory = package.directory; templateSHA256 = package.templateSHA256
        manifestSHA256 = package.manifestSHA256; vocabSHA256 = package.vocabSHA256; spanBudget = package.spanBudget
        library = package.library; router = package.router; levelMap = package.levelMap; finderLoop = package.finderLoop
        defaultQualityLevels = package.defaultQualityLevels
        self.finders = finders; self.qualityLevels = qualityLevels
    }

    /// This package routing at the estate's quality levels: kind → level (a
    /// kind not named, or named at a level outside `FactQualityLevel.levels`,
    /// is at the default). Each kind takes the level map's rule at its level,
    /// else at the next looser level with one, else keeps its bins cut. The
    /// package as loaded routes at the default level for every kind.
    public func applyingQualityLevels(_ levels: [String: Int]) throws -> FactFinderPackage {
        let resolution = Self.resolution(levelMap, levels: levels, router: router)
        return FactFinderPackage(self, finders: try Self.routed(finders, resolution, router: router), qualityLevels: resolution)
    }
}
