import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The judge manifest fields only `cross-encoder-judge-v2` reads, all
/// required there. Each integer must be written as an integer literal
/// (`JSONIntegerLiteral.int64`): `3.0` or `1e1` is refused with the field's
/// own text, as for `max_tokens` and `schema_version`.
///
/// - `scores_columns`: the width of the asset's `scores` output, at least 1;
/// - `labels`: the leading columns the softmax covers, in 1...scores_columns;
/// - `support_index`: the column whose softmax is P(true), below `labels`;
/// - `rungs`: the input lengths the asset has functions for, ascending
///   positive integers ending at `max_tokens`;
/// - `asset_sha256`: the `model` asset's fingerprint (`assetFingerprint`).
struct CrossEncoderV2Manifest: Sendable, Equatable {
    let scoresColumns: Int
    let labels: Int
    let supportIndex: Int
    let rungs: [Int]

    /// Reads and checks the fields from the manifest `bytes` (already
    /// checked well formed), for a package of `maxTokens` whose validated
    /// roles are `files` and whose pins are `filesSHA256`.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` with the first broken
    ///   field's text, in the order above.
    init(_ bytes: Data, maxTokens: Int, files: [String: String], filesSHA256: [String: String]) throws {
        let root = (try? JSONSerialization.jsonObject(with: bytes)) as? [String: Any] ?? [:]
        let integer = { (key: String) in JSONIntegerLiteral.int64(root[key]).flatMap { Int(exactly: $0) } }
        guard let scoresColumns = integer("scores_columns"), scoresColumns >= 1 else {
            throw FactExtractionError.invalidRequest("judge manifest scores_columns must be a positive integer")
        }
        guard let labels = integer("labels"), (1...scoresColumns).contains(labels) else {
            throw FactExtractionError.invalidRequest("judge manifest labels must be an integer from 1 to scores_columns")
        }
        guard let supportIndex = integer("support_index"), (0..<labels).contains(supportIndex) else {
            throw FactExtractionError.invalidRequest("judge manifest support_index must be an integer below labels")
        }
        let listed = root["rungs"] as? [Any] ?? []
        let rungs = listed.compactMap { JSONIntegerLiteral.int64($0).flatMap { Int(exactly: $0) } }
        // Strictly ascending from a first rung of at least 1 makes every rung positive.
        guard !rungs.isEmpty, rungs.count == listed.count, rungs[0] >= 1, rungs.last == maxTokens,
              zip(rungs, rungs.dropFirst()).allSatisfy({ $0 < $1 }) else {
            throw FactExtractionError.invalidRequest("judge manifest rungs must be ascending positive integers ending at max_tokens")
        }
        guard let model = files["model"], let declared = root["asset_sha256"] as? String,
              declared == Self.assetFingerprint(asset: model, filesSHA256: filesSHA256) else {
            throw FactExtractionError.invalidRequest("judge manifest asset_sha256 does not match the model asset")
        }
        self.scoresColumns = scoresColumns
        self.labels = labels
        self.supportIndex = supportIndex
        self.rungs = rungs
    }

    /// The bundle fingerprint of the asset directory `asset`, from the pins
    /// under it: the SHA-256 of one line per file, `"<path relative to the
    /// asset>\0<sha256 hex>\n"`, the lines in the UTF-8 byte order of the
    /// relative paths.
    static func assetFingerprint(asset: String, filesSHA256: [String: String]) -> String {
        let prefix = asset + "/"
        let lines = filesSHA256.filter { $0.key.hasPrefix(prefix) }
            .map { (path: String($0.key.dropFirst(prefix.count)), sha256: $0.value) }
            .sorted { Array($0.path.utf8).lexicographicallyPrecedes(Array($1.path.utf8)) }
            .map { $0.path + "\0" + $0.sha256 + "\n" }
        return SelectorTemplatePackage.sha256(Data(lines.joined().utf8))
    }
}
