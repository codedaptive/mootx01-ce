// ModelsManifest+Load.swift
//
// Where the shipped manifest lives, and loading a manifest from a path or URL.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

extension ModelsManifest {
    /// The shipped manifest in the installed share of `executableURL`,
    /// `<share>/models.json` (`MootProductIdentity.InstalledShare`, the share
    /// the fact-extractor builder searches for an installed NuExtract).
    static func defaultURL(executableURL: URL) -> URL {
        MootProductIdentity.InstalledShare.shareDirectory(executableURL: executableURL)
            .appendingPathComponent("models.json", isDirectory: false)
    }

    /// The manifest at `location`: a path, or a `file` or `https` URL.
    ///
    /// - Throws: `ModelInstallError` when it cannot be read or is invalid.
    static func load(_ location: String) async throws -> ModelsManifest {
        let url: URL
        if location.hasPrefix("https://") || location.hasPrefix("file://") {
            guard let parsed = packageURL(location) else { throw ModelInstallError("models manifest URL is invalid") }
            url = parsed
        } else {
            url = URL(fileURLWithPath: location)
        }
        let data: Data
        if url.isFileURL {
            guard let attributes = try? FileManager.default.attributesOfItem(atPath: url.path),
                  attributes[.type] as? FileAttributeType == .typeRegular,
                  let size = attributes[.size] as? Int, size <= maximumBytes,
                  let bytes = try? Data(contentsOf: url) else {
                throw ModelInstallError("models manifest \(url.path) is not a readable file within its size bound")
            }
            data = bytes
        } else {
            let downloaded = FileManager.default.temporaryDirectory.appendingPathComponent("models-manifest-\(UUID().uuidString).json")
            defer { try? FileManager.default.removeItem(at: downloaded) }
            do { try await CappedDownload.fetch(url, to: downloaded, cap: Int64(maximumBytes)) }
            catch let error as ModelInstallError { throw ModelInstallError("models manifest \(location) could not be fetched: \(error.reason)") }
            guard let bytes = try? Data(contentsOf: downloaded) else { throw ModelInstallError("models manifest \(location) could not be read") }
            data = bytes
        }
        return try ModelsManifest(data: data)
    }
}
