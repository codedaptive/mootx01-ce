import FactExtractionKit
import Foundation

extension FactFinderPackage {
    private struct Manifest: Decodable {
        struct RawFinder: Decodable {
            let labels: [String]
            let label_texts: [String: String]
            let variants: [String: [String]]
        }
        let schema_version: Int
        let architecture: String
        let diagnostic_only: Bool?
        let template_sha256: String
        let template_files_sha256: [String: String]
        let template_identity_format: String
        let router_config_sha256: String
        let level_map_sha256: String?
        let finder_loop_sha256: String?
        let span_budget: Int
        let finders: [String: RawFinder]

        enum CodingKeys: String, CodingKey {
            case schema_version, architecture, diagnostic_only, template_sha256, template_files_sha256
            case template_identity_format, router_config_sha256, level_map_sha256, finder_loop_sha256, span_budget, finders
        }

        init(from decoder: Decoder) throws {
            let values = try decoder.container(keyedBy: CodingKeys.self)
            schema_version = try values.decode(Int.self, forKey: .schema_version)
            architecture = try values.decode(String.self, forKey: .architecture)
            diagnostic_only = try values.decodeIfPresent(Bool.self, forKey: .diagnostic_only)
            template_sha256 = try values.decode(String.self, forKey: .template_sha256)
            template_files_sha256 = try values.decode([String: String].self, forKey: .template_files_sha256)
            template_identity_format = try values.decode(String.self, forKey: .template_identity_format)
            router_config_sha256 = try values.decode(String.self, forKey: .router_config_sha256)
            level_map_sha256 = try values.decodeIfPresent(String.self, forKey: .level_map_sha256)
            finder_loop_sha256 = try values.decodeIfPresent(String.self, forKey: .finder_loop_sha256)
            span_budget = values.contains(.span_budget) ? try values.decode(Int.self, forKey: .span_budget) : 510
            finders = try values.decode([String: RawFinder].self, forKey: .finders)
        }
    }

    /// Reads and validates the package at `directory`.
    ///
    /// - Parameters:
    ///   - runtime: the GLiClass runtime this port loads, `gliclass-coreai`.
    ///   - thresholdMode: the estate's `fact_extraction.threshold_mode`
    ///     setting, which overrides the router config's own; nil applies the
    ///     package's (`FactRouterConfig.init(data:thresholdMode:)`).
    /// - Throws: `FactExtractionError.invalidRequest` naming the refused
    ///   family (the router's curves refusal names the group, and a pinned
    ///   finder loop file's parameter refusal passes through unchanged), or
    ///   the library's own `FactTemplateLibraryError`.
    public init(directory: URL, runtime: String, thresholdMode: FactRouterThresholdMode? = nil) throws {
        let manifestData: Data, manifest: Manifest
        do {
            manifestData = try Data(contentsOf: directory.appendingPathComponent("selector_manifest.json"))
            // Text both ports' parsers read alike, before the decoder (`FactJSONKeys.wellFormed`): Foundation
            // decodes a byte-order mark or a trailing comma that serde_json refuses.
            guard FactJSONKeys.wellFormed(manifestData) else { throw FactExtractionError.invalidRequest("invalid finder package manifest") }
            manifest = try JSONDecoder().decode(Manifest.self, from: manifestData)
        } catch { throw FactExtractionError.invalidRequest("invalid finder package manifest") }
        // A repeated key would read as its first value here and its last in Rust.
        guard !FactJSONKeys.hasDuplicate(manifestData) else { throw FactExtractionError.invalidRequest("invalid finder package manifest") }
        guard manifest.schema_version == 3, manifest.architecture == Self.architectureName,
              manifest.diagnostic_only != true, manifest.finders.keys.sorted() == Self.finderNames,
              (1...RuntimeArcticFactSelector.maximumSpanBudget).contains(manifest.span_budget)
        else { throw FactExtractionError.invalidRequest("invalid finder package manifest") }
        let library = try SelectorTemplatePackage.verifiedLibrary(directory: directory,
            filesSHA256: manifest.template_files_sha256, templateSHA256: manifest.template_sha256,
            identityFormat: manifest.template_identity_format)
        let routerRefusal = FactExtractionError.invalidRequest("invalid finder router")
        guard let routerData = try? Data(contentsOf: directory.appendingPathComponent("router_config.json")),
              SelectorTemplatePackage.sha256(routerData) == manifest.router_config_sha256 else { throw routerRefusal }
        let router = try FactRouterConfig(data: routerData, thresholdMode: thresholdMode)
        guard router.groups.keys.sorted() == Self.finderNames else { throw routerRefusal }
        let levelMap = try Self.levelMap(directory: directory, pinned: manifest.level_map_sha256, router: router)
        let finderLoop = try Self.finderLoop(directory: directory, pinned: manifest.finder_loop_sha256)
        var finders: [Finder] = [], seen = Set<String>()
        for name in Self.finderNames {
            let raw = manifest.finders[name]!, group = router.groups[name]!
            guard !raw.labels.isEmpty, zip(raw.labels, raw.labels.dropFirst()).allSatisfy({ $0 < $1 }),
                  Set(raw.label_texts.keys) == Set(raw.labels),
                  raw.label_texts.values.allSatisfy({ !$0.isEmpty && GliclassPrompt.reservedMarker(in: $0) == nil })
            else { throw FactExtractionError.invalidRequest("invalid finder labels") }
            guard Set(raw.labels) == Set(library.templates.values.filter { $0.shape.rawValue == name }.map(\.template))
            else { throw FactExtractionError.invalidRequest("finder labels differ from templates") }
            guard group.templates == raw.labels else { throw routerRefusal }
            guard Set(raw.variants.keys) == Set(group.variants) else { throw FactExtractionError.invalidRequest("invalid finder members") }
            // A seed directory is a `FactRouterID` (so one plain lowercase path component), used once in the
            // package, and, when it exists, the package's own child: a link, even to a sibling seed, is refused,
            // because it would load another member's files under this name.
            let root = directory.resolvingSymlinksInPath().standardizedFileURL
            for subdirectory in raw.variants.values.joined() {
                let child = directory.appendingPathComponent(subdirectory, isDirectory: true)
                let escapes = FileManager.default.fileExists(atPath: child.path)
                    && child.resolvingSymlinksInPath().standardizedFileURL.path
                        != root.appendingPathComponent(subdirectory).standardizedFileURL.path
                guard FactRouterID.valid(subdirectory), seen.insert(subdirectory).inserted, !escapes
                else { throw FactExtractionError.invalidRequest("invalid finder members") }
            }
            guard raw.variants.values.allSatisfy({ !$0.isEmpty }) else { throw FactExtractionError.invalidRequest("invalid finder members") }
            var variants: [Variant] = []
            for id in group.variants {
                // `FactRouterConfig` admits only `gliclass` and `arctic` models.
                let kind = FactFinderMember(rawValue: router.variantModels[id]!)!
                var seeds: [Seed] = []
                for subdirectory in raw.variants[id]! {
                    let url = directory.appendingPathComponent(subdirectory, isDirectory: true)
                    switch kind {
                    case .gliclass:
                        let member = try GliclassMemberManifest(directory: url, runtime: runtime)
                        guard member.labels == raw.labels, member.maxLabels == raw.labels.count
                        else { throw FactExtractionError.invalidRequest("invalid GLiClass finder member") }
                        try Self.checkGliclassBoundaries(member: url, labelTexts: raw.label_texts)
                        seeds.append(Seed(name: subdirectory, directory: url, gliclass: member, arctic: nil))
                    case .arctic:
                        let member = try ArcticMemberManifest(directory: url)
                        guard Set(member.labels) == Set(raw.labels) else { throw FactExtractionError.invalidRequest("invalid Arctic finder member") }
                        guard let largest = member.sequenceLengths.last, largest >= manifest.span_budget + 2
                        else { throw FactExtractionError.invalidRequest("invalid Arctic finder member") }
                        seeds.append(Seed(name: subdirectory, directory: url, gliclass: nil, arctic: member))
                    }
                }
                variants.append(Variant(id: id, kind: kind, seeds: seeds))
            }
            finders.append(Finder(name: name, labels: raw.labels, labelTexts: raw.label_texts, variants: variants, router: group))
        }
        let vocab: Data
        do { vocab = try Data(contentsOf: directory.appendingPathComponent("vocab.txt")) }
        catch { throw FactExtractionError.invalidRequest("invalid finder package manifest") }
        self.directory = directory
        templateSHA256 = manifest.template_sha256
        manifestSHA256 = SelectorTemplatePackage.sha256(manifestData)
        vocabSHA256 = SelectorTemplatePackage.sha256(vocab)
        spanBudget = manifest.span_budget
        self.library = library
        self.router = router
        self.levelMap = levelMap
        self.finderLoop = finderLoop
        let resolution = Self.resolution(levelMap, levels: [:], router: router)
        self.qualityLevels = resolution
        self.defaultQualityLevels = resolution
        self.finders = try Self.routed(finders, resolution, router: router)
    }
}
