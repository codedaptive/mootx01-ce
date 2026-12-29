// ModelDirectoryResolver+Verification.swift
//
// The integrity check `ModelDirectoryResolver.encoderModelDirectory` runs on
// each slot it finds (search order: ModelDirectoryResolver.swift).
//
// Integrity: for each slot found, the vocab.txt sha256 is verified against
// the hardcoded tokenizer_hash constant for that model. A mismatch returns
// nil and logs once so a stale bundle does not silently produce wrong vectors.
// The large model files (the .aimodel assets) are NOT re-hashed at
// resolve time — they are sealed at build time by the packaging step.
//
// Adding a new model: add its tokenizer_hash to `knownTokenizerHashes` and
// add its file list to `requiredFiles`. The packaging pipeline then builds
// and places the model directory in the bundle. The cross encoder resolves
// through the same three slots under its profile's `modelID`.

import CryptoKit
import CorpusKit
import Foundation
import MootProductIdentity
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKitProviders.ModelDirectoryResolver")

extension ModelDirectoryResolver {

    // MARK: - Known model constants

    private static let knownTokenizerHashes: [String: String] = [
        // all-MiniLM-L6-v2 at revision 1110a243fdf4706b3f48f1d95db1a4f5529b4d41.
        "minilm-l6-v2-w60": "07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3",
        // The packaged cross encoder (ms-marco-MiniLM-L-6-v2 at revision
        // 233902d25c440f23af6f7d6e94d2946bac0bee0a) ships the same uncased
        // BERT vocabulary; its profile pins the same digest.
        CrossEncoderProfile.minilmL6.modelID: CrossEncoderProfile.minilmL6.tokenizerHash,
    ].merging([EncoderModelSeed.modelID: EncoderModelSeed.tokenizerHash]) { _, seeded in seeded }

    private static let requiredFiles: [String: [[String]]] = {
        let cross = CoreAITwoAssetNames(artifactName: CrossEncoderProfile.minilmL6.artifactName)
        let spanSets = { (modelID: String) in
            SpanAssetForm.fileSets(artifactName: spanArtifactName(for: modelID)).map { $0 + ["vocab.txt"] }
        }
        return [
            "minilm-l6-v2-w60": spanSets("minilm-l6-v2-w60"),
            "arctic-embed-s-w60": spanSets("arctic-embed-s-w60"),
            CrossEncoderProfile.minilmL6.modelID: [[cross.embed, cross.encode, "vocab.txt"]],
        ]
    }()

    static func verified(
        directory: URL,
        modelID: String,
        source: String
    ) -> URL? {
        let fm = FileManager.default
        guard fm.fileExists(atPath: directory.path) else { return nil }

        guard let requiredSets = requiredFiles[modelID] else {
            log.error("ModelDirectoryResolver: unknown model ID \(modelID, privacy: .public) — no required-file list")
            return nil
        }
        let missing = requiredSets.map { set in
            set.first { !fm.fileExists(atPath: directory.appendingPathComponent($0).path) }
        }
        guard missing.contains(where: { $0 == nil }) else {
            let file = missing.last.flatMap { $0 } ?? ""
            log.info("ModelDirectoryResolver: \(source, privacy: .public) slot missing \(file, privacy: .public) for \(modelID, privacy: .public)")
            return nil
        }

        // Verify vocab.txt sha256 as the integrity sentinel.
        // The large model files (the .aimodel assets) are sealed by the
        // build pipeline and not re-hashed here; vocab.txt is cheap (231 KB).
        let vocabURL = directory.appendingPathComponent("vocab.txt")
        guard let expectedHash = knownTokenizerHashes[modelID] else {
            log.error("ModelDirectoryResolver: no known tokenizer_hash for \(modelID, privacy: .public)")
            return nil
        }
        guard let actualHash = sha256Hex(of: vocabURL) else {
            log.error("ModelDirectoryResolver: cannot read vocab.txt at \(vocabURL.path, privacy: .public)")
            return nil
        }
        guard actualHash == expectedHash else {
            log.error("""
                ModelDirectoryResolver: vocab.txt sha256 mismatch for \
                \(modelID, privacy: .public) in \(source, privacy: .public) slot — \
                expected \(expectedHash, privacy: .public), got \(actualHash, privacy: .public). \
                Model directory ignored; session runs lexical-only.
                """)
            return nil
        }

        return directory
    }

    /// Compute sha256 of a file and return the lowercase hex digest.
    /// Returns nil when the file cannot be read.
    private static func sha256Hex(of url: URL) -> String? {
        guard let data = try? Data(contentsOf: url, options: .mappedIfSafe) else {
            return nil
        }
        let digest = SHA256.hash(data: data)
        return digest.map { String(format: "%02x", $0) }.joined()
    }
}
