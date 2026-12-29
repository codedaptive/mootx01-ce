import CryptoKit
import FactExtractionKit
import Foundation

/// Rules every template-selector package shares, whichever selector it holds
/// (the two finders or the standalone Arctic selector).
public enum SelectorTemplatePackage {
    /// The identity rule both package kinds use for `templates/*.json`.
    public static let identityFormat = "filename-tab-sha256-newline-v1"
    /// The single-selector GLiClass package of contract 1.x. The two finders
    /// replace it, so a package declaring it is refused with
    /// `gliclassV1Refusal`.
    public static let gliclassV1Architecture = "gliclass-template-selector-v1"
    /// Why a `gliclass-template-selector-v1` package is refused, in both ports.
    public static let gliclassV1Refusal =
        "GLiClass selector package v1 (gliclass-template-selector-v1) is refused: the two finders replace it; install a kgf-finders-v2 package"
    /// The finder package of contract C4 v2 (per-template gates). The finder
    /// router replaces its gates, so a package declaring it is refused with
    /// `findersV1Refusal`.
    public static let findersV1Architecture = "kgf-finders-v1"
    /// Why a `kgf-finders-v1` package is refused, in both ports.
    public static let findersV1Refusal =
        "finder package v1 (kgf-finders-v1) is refused: the finder router replaces its gates; install a kgf-finders-v2 package"

    /// The `architecture` a package's `selector_manifest.json` declares
    /// (`kgf-finders-v2` or `arctic-cls-multihead-v1`). The activation reads it
    /// first to choose the selector; the chosen selector then validates the
    /// whole manifest.
    ///
    /// - Throws: `FactExtractionError.invalidRequest`, with the texts both
    ///   ports give: "selector manifest is unreadable"; "selector manifest is
    ///   not JSON" when it is not well formed for both parsers
    ///   (`FactJSONKeys.wellFormed`, a strict parse included); "selector
    ///   manifest repeats a key" (Foundation keeps a repeated key's first value
    ///   and serde_json its last, so a repeated `architecture` would send the
    ///   ports to different selectors); "selector manifest names no
    ///   architecture" when it is not an object or has no string
    ///   `architecture`.
    public static func architecture(directory: URL) throws -> String {
        let data: Data
        do { data = try Data(contentsOf: directory.appendingPathComponent("selector_manifest.json")) }
        catch { throw FactExtractionError.invalidRequest("selector manifest is unreadable") }
        // Every selector path (activation, the installed library, the Arctic loaders) and status start here, so
        // text both ports do not read alike, or that repeats a key, stops here with one text in both.
        guard FactJSONKeys.wellFormed(data) else { throw FactExtractionError.invalidRequest("selector manifest is not JSON") }
        guard !FactJSONKeys.hasDuplicate(data) else { throw FactExtractionError.invalidRequest("selector manifest repeats a key") }
        guard let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let architecture = root["architecture"] as? String else {
            throw FactExtractionError.invalidRequest("selector manifest names no architecture")
        }
        return architecture
    }

    /// Checks `templates/` against the manifest's identity and loads it. The
    /// `*.json` file set must equal `filesSHA256`'s keys, each file's SHA-256
    /// must match, and the SHA-256 of the sorted `name\tsha\n` lines must equal
    /// `templateSHA256` (the Rust twin is `template_directory_digest`).
    ///
    /// - Throws: `FactExtractionError.invalidRequest` on any mismatch, or the
    ///   library's own error when a definition is invalid.
    public static func verifiedLibrary(directory: URL, filesSHA256: [String: String], templateSHA256: String,
                                       identityFormat format: String) throws -> FactTemplateLibrary {
        guard format == identityFormat, !filesSHA256.isEmpty else {
            throw FactExtractionError.invalidRequest("unsupported selector template identity")
        }
        let templates = directory.appendingPathComponent("templates", isDirectory: true)
        let names = try FileManager.default.contentsOfDirectory(atPath: templates.path).filter { $0.hasSuffix(".json") }
        guard Set(names) == Set(filesSHA256.keys) else { throw FactExtractionError.invalidRequest("selector template file set differs") }
        var identity = ""
        for name in names.sorted() {
            guard !name.contains("/"), !name.contains("\\"), name != ".", name != ".." else { throw FactExtractionError.invalidRequest("invalid template filename") }
            let digest = sha256(try Data(contentsOf: templates.appendingPathComponent(name)))
            guard digest == filesSHA256[name] else { throw FactExtractionError.invalidRequest("selector template hash differs") }
            identity += name + "\t" + digest + "\n"
        }
        guard sha256(Data(identity.utf8)) == templateSHA256 else { throw FactExtractionError.invalidRequest("selector template identity differs") }
        return try FactTemplateLibrary(directory: templates, digest: templateSHA256)
    }

    /// The template library the selector in the package at `directory` uses,
    /// loaded the way the product activation loads it: a finder package
    /// through `FactFinderPackage` (GLiClass members for `gliclass-coreai`),
    /// an Arctic package through `ArcticSelectorManifest` (the verified
    /// library under its `template_sha256`). `mootx01 upgrade` re-projects
    /// stored template facts against this library. The Rust twin is
    /// `selector_package::installed_template_library`.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` for an unreadable or
    ///   unsupported package (`gliclassV1Refusal` for a v1 GLiClass package,
    ///   `findersV1Refusal` for a v1 finder package),
    ///   or the library's own `FactTemplateLibraryError`.
    public static func installedLibrary(directory: URL) throws -> FactTemplateLibrary {
        switch try architecture(directory: directory) {
        case FactFinderPackage.architectureName:
            return try FactFinderPackage(directory: directory, runtime: "gliclass-coreai").library
        case "arctic-cls-multihead-v1":
            return try FactTemplateLibrary(directory: directory.appendingPathComponent("templates", isDirectory: true),
                digest: ArcticSelectorManifest(directory: directory).templateSHA256)
        case gliclassV1Architecture:
            throw FactExtractionError.invalidRequest(gliclassV1Refusal)
        case findersV1Architecture:
            throw FactExtractionError.invalidRequest(findersV1Refusal)
        default:
            throw FactExtractionError.invalidRequest("unsupported selector architecture")
        }
    }

    static func sha256(_ bytes: Data) -> String { SHA256.hash(data: bytes).map { String(format: "%02x", $0) }.joined() }
}
