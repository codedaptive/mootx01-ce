// ModelsManifest.swift
//
// The models manifest (`models.json`): its kinds, bounds, runtimes and validating parse.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

/// The models manifest, `models.json`: `schema_version` 1 and a `packages`
/// list. Each entry:
///   - `id`: the package id, a single path component (`InstalledModelPackage.isPackageID`);
///   - `kind`: `finder` | `extractor` | `judge` | `base` | `adapter`;
///     `shape` (`fact` | `factoid`) only on a finder, and optional there,
///     because one `kgf-finders-v2` package holds both finders;
///   - `runtime`: `coreai` | `candle` | `onnx`; a base or adapter takes only
///     `coreai` or `onnx`. One tarball for both runtimes
///     has two entries with distinct ids and the same `url`, `sha256` and `files`;
///   - `url`: an `https` or `file` URL of the release tarball, `sha256` its digest;
///   - `weights_id`: `<name>@<sha256>` (`ModelWeightsID`);
///   - `files`: every file of the package, `{path, sha256, bytes}`;
///   - `default`: whether `--defaults` and `mootx01 upgrade` install it (absent: false).
/// Integers are JSON integer literals; unknown keys are ignored.
struct ModelsManifest: Equatable {
    enum Kind: String, CaseIterable { case finder, extractor, judge, base, adapter }

    static let defaultKinds: [Kind] = [.finder, .extractor, .judge, .base, .adapter]

    static let schemaVersion: Int64 = 1
    /// A manifest lists packages and their files; anything larger is refused unread.
    static let maximumBytes = 4 << 20
    static let runtimes: Set<String> = ["coreai", "candle", "onnx"]
    /// The runtimes this port takes: the installer's runtime (`ModelsCommand.installer` passes `coreai`).
    static let portRuntimes: [String] = ["coreai"]

    let packages: [Entry]

    /// Parse and validate manifest bytes.
    ///
    /// - Throws: `ModelInstallError` naming the broken rule.
    init(data: Data) throws {
        guard data.count <= Self.maximumBytes,
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw ModelInstallError("models manifest does not parse")
        }
        guard JSONIntegerLiteral.int64(root["schema_version"]) == Self.schemaVersion else {
            throw ModelInstallError("models manifest schema_version is unsupported")
        }
        guard let rawPackages = root["packages"] as? [Any] else { throw ModelInstallError("models manifest has no packages") }
        var entries: [Entry] = []
        for raw in rawPackages {
            guard let object = raw as? [String: Any] else { throw ModelInstallError("models manifest has an invalid package entry") }
            entries.append(try Self.entry(object))
        }
        guard Set(entries.map(\.id)).count == entries.count else { throw ModelInstallError("models manifest lists a package id twice") }
        try Self.refuseSecondDefault(entries)
        packages = entries
    }

    private static func entry(_ object: [String: Any]) throws -> Entry {
        func text(_ key: String) throws -> String {
            guard let value = object[key] as? String, !value.isEmpty else { throw ModelInstallError("models manifest entry has no \(key)") }
            return value
        }
        let id = try text("id")
        func refuse(_ reason: String) -> ModelInstallError { ModelInstallError("models manifest entry \(id): \(reason)") }
        guard InstalledModelPackage.isPackageID(id) else { throw ModelInstallError("models manifest entry id is invalid") }
        guard let kind = Kind(rawValue: try text("kind")) else { throw refuse("kind is not finder, extractor, judge, base or adapter") }
        var shape: String?
        switch object["shape"] {
        case nil, is NSNull: shape = nil
        case let value as String where kind == .finder && ["fact", "factoid"].contains(value): shape = value
        default: throw refuse("shape is fact or factoid, on a finder only")
        }
        let runtime = try text("runtime")
        guard runtimes.contains(runtime) else { throw refuse("runtime is not coreai, candle or onnx") }
        if runtime != "coreai", runtime != "onnx" {
            if kind == .base { throw refuse("a base runtime is coreai or onnx") }
            if kind == .adapter { throw refuse("an adapter runtime is coreai or onnx") }
        }
        guard let url = Self.packageURL(try text("url")) else { throw refuse("url is not an https or file URL") }
        let sha256 = try text("sha256")
        guard sha256.count == 64, sha256.utf8.allSatisfy({ (48...57).contains($0) || (97...102).contains($0) }) else {
            throw refuse("sha256 is not 64 lowercase hex characters")
        }
        let weightsID = try text("weights_id")
        guard ModelWeightsID.isValid(weightsID) else { throw refuse("weights_id is not <name>@<sha256>") }
        guard let rawFiles = object["files"] as? [Any], !rawFiles.isEmpty else { throw refuse("files lists nothing") }
        var files: [InstalledModelPackage.File] = []
        for raw in rawFiles {
            guard let file = raw as? [String: Any], let path = file["path"] as? String, let sha = file["sha256"] as? String,
                  let bytes = JSONIntegerLiteral.int64(file["bytes"]) else { throw refuse("files holds an invalid entry") }
            files.append(InstalledModelPackage.File(path: path, sha256: sha, bytes: bytes))
        }
        // The record's own rules (paths, digests, sizes, no duplicate) apply to the manifest's list.
        do {
            _ = try InstalledModelPackage(id: id, kind: kind.rawValue, runtime: runtime, archiveSHA256: sha256,
                                          weightsID: weightsID, files: files)
        } catch let error as InstalledModelPackageError { throw refuse(error.reason) }
        var isDefault = false
        switch object["default"] {
        case nil, is NSNull: isDefault = false
        case let number as NSNumber where CFGetTypeID(number) == CFBooleanGetTypeID(): isDefault = number.boolValue
        default: throw refuse("default is not a boolean")
        }
        return Entry(id: id, kind: kind, shape: shape, runtime: runtime, url: url, sha256: sha256,
                     weightsID: weightsID, files: files, isDefault: isDefault)
    }
}
