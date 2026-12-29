// ModelPackageInstaller.swift
//
// The model install path: a models manifest (`models.json`) names each model
// package's release tarball, its sha256, its weights ID and every file it
// holds; the installer fetches the tarball, checks it, places the package at
// `<settingsDir>/models/<id>/` and writes any `fact_extraction` keys that
// select it. `mootx01 models install` and the `mootx01 upgrade` model step
// both run it.
//
// One install, in order:
//   1. fetch the tarball beside the models directory (`https` through
//      URLSession, `file` by copy);
//   2. check its sha256 against the manifest (`ReleaseDownloader.sha256Hex`);
//   3. refuse unsafe members by name and any member that is not a regular
//      file or directory (`ReleaseDownloader.validateTarballMembers`,
//      `validateRegularMembers`);
//   4. extract into a temporary sibling of the target and require its files to
//      be exactly the manifest's, each of its pinned size and sha256; write the
//      install record (`InstalledModelPackage`) there;
//   5. validate the package with the activation's own code
//      (`ProcessModelRuntime.validateInstalledPackage`), so a package the
//      product would refuse is never placed, and an earlier good package
//      survives a bad release;
//   6. rename it into place (an earlier package is moved aside first and
//      removed after) and write its keys. A base or adapter has none.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

/// The installer for one settings directory and this port's runtime.
struct ModelPackageInstaller: Sendable {
    /// The name prefix of an earlier package moved aside during an install
    /// (`<models>/.replaced-<id>-<token>`); `statusLines` shows one a failed
    /// install kept.
    static let keptPrefix = ".replaced-"

    /// The activation's validation of a placed package; for an extractor it
    /// returns the weights ID its export receipt states. A base or adapter
    /// returns a bare weights digest: `checkpoint_sha256` for a base, the
    /// sha256 of `adapter.safetensors` for an adapter.
    typealias Validate = @Sendable (_ kind: String, _ directory: URL, _ selectorDirectory: URL?) throws -> String?
    /// The `fact_extraction` keys that select a placed package.
    typealias Keys = @Sendable (_ kind: String, _ directory: URL) throws -> [String: String]
    /// Copy the tarball at the URL to the file URL, refusing one past the byte cap.
    typealias Fetch = @Sendable (_ source: URL, _ destination: URL, _ cap: Int64) async throws -> Void
    /// Move a path (`FileManager.moveItem`; a seam so a test can fail a move).
    typealias Move = @Sendable (_ source: URL, _ destination: URL) throws -> Void
    /// Remove the runtime's compiled-model cache entries of the assets of the
    /// package placed at the directory (`CoreAICompiledCache.clear`).
    typealias ClearCompiledCache = @Sendable (_ directory: URL) throws -> Void
    typealias CompilePackage = @Sendable (_ directory: URL, _ selectorDirectory: URL?, _ units: [ModelComputeUnit]) async
        -> ModelCompileReport

    /// Why a placement was refused, and whether the moved-aside earlier
    /// package must be kept because it could not be put back: the reason names it.
    struct Refusal: Error { let reason: String; let keepReplaced: Bool }

    let settingsDirectory: URL
    /// The runtime this port installs: `coreai`.
    let runtime: String
    let validate: Validate
    let keys: Keys
    let fetch: Fetch
    /// Run after a finder or judge package is installed or found already
    /// installed, so its assets compile afresh on their next load.
    let clearCompiledCache: ClearCompiledCache
    var move: Move = { try FileManager.default.moveItem(at: $0, to: $1) }
    var compile: CompilePackage? = nil

    var modelsDirectory: URL { MootProductIdentity.InstalledShare.configuredModelsDirectory(configurationDirectory: settingsDirectory) }

    /// Install `entry`, or report why not. A package for the other port's
    /// runtime is skipped with a reason.
    func install(_ entry: ModelsManifest.Entry, selectorDirectory: URL? = nil) async -> ModelInstallOutcome {
        guard entry.runtime == runtime else {
            return .skipped(id: entry.id, reason: "the package is for the \(entry.runtime) runtime; this port installs \(runtime)")
        }
        do { return try await place(entry, selectorDirectory: selectorDirectory) }
        catch let error as ModelInstallError { return .refused(id: entry.id, reason: error.reason) }
        catch { return .refused(id: entry.id, reason: "\(error)") }
    }

    func installDefaults(_ manifest: ModelsManifest) async -> [ModelInstallOutcome] {
        var outcomes: [ModelInstallOutcome] = []
        for entry in Self.defaultEntries(manifest) { outcomes.append(await install(entry)) }
        return outcomes
    }

    static func defaultEntries(_ manifest: ModelsManifest) -> [ModelsManifest.Entry] {
        ModelsManifest.defaultKinds.flatMap { kind in
            manifest.packages.filter { $0.isDefault && $0.kind == kind }
        }
    }
}
