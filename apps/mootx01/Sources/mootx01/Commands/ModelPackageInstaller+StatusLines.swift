// ModelPackageInstaller+StatusLines.swift
//
// The installed model packages, one line each, for `mootx01 status`.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

extension ModelPackageInstaller {
    /// The installed packages under `settingsDirectory`, one line each with
    /// its weights ID, for `mootx01 status`. A directory whose record does not
    /// read says so.
    static func statusLines(settingsDirectory: URL) -> [String] {
        let models = MootProductIdentity.InstalledShare.configuredModelsDirectory(configurationDirectory: settingsDirectory)
        let names = ((try? FileManager.default.contentsOfDirectory(atPath: models.path)) ?? [])
            .filter { !$0.hasPrefix(".") || $0.hasPrefix(keptPrefix) }.sorted()
        var lines: [String] = []
        for name in names {
            let directory = models.appendingPathComponent(name, isDirectory: true)
            if name.hasPrefix(keptPrefix) {
                // An earlier package a failed install could not restore: shown so its bytes are not lost from view.
                let id = ((try? InstalledModelPackage.read(directory: directory)) ?? nil)
                    .map { "\($0.id) (weights \($0.weightsID))" } ?? "an unreadable package"
                lines.append("  \(name): earlier package \(id) kept after a failed install; move it back or remove it")
                continue
            }
            switch Result(catching: { try InstalledModelPackage.read(directory: directory) }) {
            case .success(let record?):
                lines.append("  \(record.id) (\(record.kind), \(record.runtime)): weights \(record.weightsID)")
            case .success(nil): continue
            case .failure(let error): lines.append("  \(name): unreadable install record (\(error))")
            }
        }
        return lines
    }
}
