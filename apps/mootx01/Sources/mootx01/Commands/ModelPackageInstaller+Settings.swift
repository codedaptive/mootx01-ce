// ModelPackageInstaller+Settings.swift
//
// The installer's reads and writes of the `fact_extraction` settings keys.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

extension ModelPackageInstaller {
    /// The configured `fact_extraction.selector_package`, for a judge
    /// installed on its own.
    func configuredSelector() -> URL? {
        guard let data = try? Data(contentsOf: settingsDirectory.appendingPathComponent("config.json")),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let path = (root["fact_extraction"] as? [String: Any])?["selector_package"] as? String,
              path.hasPrefix("/") else { return nil }
        return URL(fileURLWithPath: path, isDirectory: true)
    }

    /// Write the `fact_extraction` keys whose current value differs, all in
    /// one `Settings.writeValues` merge, which preserves every other key: an
    /// extractor's two keys are both written or neither is.
    func writeKeys(_ keys: [String: String]) throws {
        let data = try? Data(contentsOf: settingsDirectory.appendingPathComponent("config.json"))
        let current = (data.flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: Any] }?["fact_extraction"]
            as? [String: Any]) ?? [:]
        let changed = keys.filter { key, value in current[key] as? String != value }
        guard !changed.isEmpty else { return }
        do {
            try MootProductIdentity.Settings.writeValues(changed, inSection: "fact_extraction",
                                                         configurationDirectory: settingsDirectory)
        } catch let error as MootProductIdentity.Settings.WriteError { throw ModelInstallError(error.reason) }
    }
}
