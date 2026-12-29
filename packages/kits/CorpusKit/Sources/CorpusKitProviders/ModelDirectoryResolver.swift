// ModelDirectoryResolver.swift
//
// Locates the encoder model directory for a given model ID.
// `SpanEncoderFactory` calls `encoderModelDirectory(for:dataDirectory:)`
// and treats nil as model unavailable — recall then runs lexical-only.
//
// Search order (contract §7.5 of CORPUSKIT_INTERFACE.md):
//   1. <dataDirectory>/models/<modelID>/   — the configured directory
//   2. Bundle resources <modelID>/         — the Mootx01-App targets ship the model as a resource
//   3. the installed share, <install dir>/../share/mootx01/models/<modelID>/, from
//      `MootProductIdentity.InstalledShare` (the installed-share resolver the
//      encoders and the fact extractor share; for the daemon provider bundle the
//      install dir is the directory holding the `.app`, never a path inside the bundle)
//
// The integrity check and the known models: ModelDirectoryResolver+Verification.swift.

import CorpusKit
import Foundation
import MootProductIdentity

/// Locates and integrity-verifies a bundled encoder model directory.
///
/// `SpanEncoderFactory` calls this at session startup; a nil return
/// means the model is absent and recall runs lexical-only. The call is cheap
/// on the happy path (one directory existence check, then sha256(vocab.txt)).
public enum ModelDirectoryResolver {

    // MARK: - Public API

    /// Locate the encoder model directory for `modelID`.
    ///
    /// - Parameters:
    ///   - modelID: The model identifier (e.g. `"arctic-embed-s-w60"`).
    ///   - dataDirectory: The mootx01 configuration directory (search slot 1,
    ///     `<dataDirectory>/models/<modelID>`).
    ///   - bundle: The resource bundle to search for the bundled model
    ///     (search slot 2). Defaults to `.main`; pass `Bundle.module` or a
    ///     test bundle in tests.
    ///   - executableURL: The URL of the running executable, from which
    ///     `InstalledShare` derives the installed share (search slot 3).
    ///     Defaults to nil, which uses `InstalledShare.currentExecutableURL`;
    ///     injectable for tests.
    /// - Returns: A URL pointing to the model directory if found and
    ///   vocab.txt integrity-verified; nil otherwise.
    public static func encoderModelDirectory(
        for modelID: String,
        dataDirectory: URL,
        bundle: Bundle = .main,
        executableURL: URL? = nil
    ) -> URL? {
        let searched = MootProductIdentity.InstalledShare.modelSearchDirectories(
            modelID: modelID, configurationDirectory: dataDirectory,
            executableURL: executableURL ?? MootProductIdentity.InstalledShare.currentExecutableURL)

        // Slot 1 (the configured directory) is tried first. A verified copy there wins
        // over the bundled and installed ones.
        if let url = verified(directory: searched[0], modelID: modelID, source: "configured") {
            return url
        }

        // Slot 2 (the app or test bundle) runs only when the configured directory had
        // no verified model.
        if let bundledURL = bundleSlot(modelID: modelID, bundle: bundle) {
            if let url = verified(directory: bundledURL, modelID: modelID, source: "bundle") {
                return url
            }
        }

        // Slot 3 (the installed share) runs last, and only when the search list has a
        // second entry.
        if searched.count > 1, let url = verified(directory: searched[1], modelID: modelID, source: "installed share") {
            return url
        }

        return nil
    }

    // MARK: - Private helpers

    /// Returns the model directory URL inside a resource bundle.
    ///
    /// The bundle is expected to contain a folder named `<modelID>` at its
    /// top level (for app targets: placed via the `resources` section of the
    /// target in project.yml; for the plugin: beside the binary in the plugin
    /// bundle). Returns nil when the bundle has no such resource.
    private static func bundleSlot(modelID: String, bundle: Bundle) -> URL? {
        // Check the root of the bundle's resource path first (the common case
        // for app targets that declare the directory as a resource).
        if let resourcePath = bundle.resourcePath {
            let dir = URL(fileURLWithPath: resourcePath, isDirectory: true)
                .appendingPathComponent(modelID, isDirectory: true)
            if FileManager.default.fileExists(atPath: dir.path) {
                return dir
            }
        }
        // Fallback: ask Bundle for a resource with the modelID as name.
        // This covers test bundles that declare the fixture via .copy() in
        // the test target's resources.
        if let url = bundle.url(forResource: modelID, withExtension: nil) {
            return url
        }
        return nil
    }
}
