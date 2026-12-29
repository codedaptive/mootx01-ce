import Foundation
import FactExtractionKit
import ModelRuntimeKit

/// Standalone Arctic selector package metadata (`arctic-cls-multihead-v1`).
/// Retrieval encoder assets cannot satisfy this contract. `threshold` and
/// `top_k` are optional: without them the selector keeps the 0.5 threshold and
/// no top-k cap (`findings`).
public struct ArcticSelectorManifest: Decodable, Sendable {
    public struct Head: Decodable, Sendable { public let kind: String; public let labels: [String] }
    public let schemaVersion: Int
    public let architecture: String
    public let diagnosticOnly: Bool?
    public let headOrder: [String]
    public let heads: [String: Head]
    public let threshold: Double?
    public let topK: Int?
    public let templateSHA256: String
    public let templateFilesSHA256: [String: String]
    public let templateIdentityFormat: String
    enum CodingKeys: String, CodingKey {
        case diagnosticOnly = "diagnostic_only"
        case schemaVersion = "schema_version", architecture, headOrder = "head_order", heads
        case threshold, topK = "top_k"
        case templateSHA256 = "template_sha256", templateFilesSHA256 = "template_files_sha256"
        case templateIdentityFormat = "template_identity_format"
    }
    public init(directory: URL) throws {
        let bytes = try Data(contentsOf: directory.appendingPathComponent("selector_manifest.json"))
        self = try JSONDecoder().decode(Self.self, from: bytes)
        // `JSONDecoder` reads an integral float (`1.0`) into `Int`; serde (Rust)
        // refuses it, so both ports accept only integer literals.
        guard JSONIntegerLiteral.keysAreIntegerLiterals(bytes, keys: ["schema_version", "top_k"]),
              diagnosticOnly != true, schemaVersion == 1, architecture == "arctic-cls-multihead-v1",
              Set(headOrder) == Set(heads.keys), Set(headOrder).count == headOrder.count,
              heads["categories"]?.kind == "multilabel",
              heads.values.allSatisfy({ ["multilabel", "categorical"].contains($0.kind)
                  && !$0.labels.isEmpty && Set($0.labels).count == $0.labels.count }),
              threshold.map({ $0.isFinite && $0 > 0 && $0 < 1 }) ?? true, topK.map({ $0 >= 1 }) ?? true
        else { throw FactExtractionError.invalidRequest("invalid selector package manifest") }
        let library = try SelectorTemplatePackage.verifiedLibrary(directory: directory, filesSHA256: templateFilesSHA256,
            templateSHA256: templateSHA256, identityFormat: templateIdentityFormat)
        guard Set(heads["categories"]!.labels) == Set(library.templates.keys) else { throw FactExtractionError.invalidRequest("selector labels differ from templates") }
        for template in library.templates.values where !template.variants.isEmpty {
            guard let head = heads["variant__" + template.template], head.kind == "multilabel",
                  Set(head.labels) == Set(template.variants.keys) else { throw FactExtractionError.invalidRequest("selector variant labels differ") }
        }
    }
    public var routingLabels: [RuntimeLabel] {
        headOrder.filter { $0 == "categories" || $0.hasPrefix("variant__") }.flatMap { head in
            heads[head]!.labels.map { .init(id: head + "/" + $0, text: $0) }
        }
    }

    /// The standalone Arctic package's list for one span, under its manifest
    /// policy: templates whose category probability is at least `threshold`
    /// are ranked by probability, highest first, ties by template name; the
    /// first `topK` are kept (all of them when nil). A kept template without
    /// variants is one entry; a kept template with variants yields an entry
    /// per variant at or above `threshold`, and none when no variant reaches
    /// it. Every entry's confidence is its template's category probability,
    /// and the list is in list order (`FactFinderList.ordered`). The finders
    /// have no top-k; this policy belongs to the standalone package's
    /// manifest. The Rust twin is `arctic_findings` in
    /// `rust-providers/src/arctic_selector.rs`; the shared vector is
    /// `Tests/Conformance/arctic_selector_policy_v1.json`.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` when `threshold` is not a
    ///   probability, `topK` is below 1, a variant head names a template
    ///   without a category score, or a probability is not finite in 0...1.
    public static func findings(categories: [String: Double], variants: [String: [String: Double]],
                                threshold: Double, topK: Int?) throws -> [FactTemplateFinding] {
        let probability = { (value: Double) in value.isFinite && (0...1).contains(value) }
        guard probability(threshold), topK.map({ $0 >= 1 }) ?? true, categories.values.allSatisfy(probability),
              variants.allSatisfy({ categories[$0.key] != nil && $0.value.values.allSatisfy(probability) })
        else { throw FactExtractionError.invalidRequest("selector category contract mismatch") }
        let ranked = categories.filter { $0.value >= threshold }
            .sorted { $0.value != $1.value ? $0.value > $1.value : $0.key < $1.key }
        var listed: [FactTemplateFinding] = []
        for (template, confidence) in topK.map({ Array(ranked.prefix($0)) }) ?? ranked {
            if let scores = variants[template] {
                listed += scores.filter { $0.value >= threshold }.map {
                    FactTemplateFinding(template: template, variant: $0.key, confidence: confidence)
                }
            } else { listed.append(FactTemplateFinding(template: template, confidence: confidence)) }
        }
        return FactFinderList.ordered(listed)
    }
}
