import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Write the user-owned modes-preference config to the estate's
    /// preferences table.
    ///
    /// Stored as a JSON object (sorted keys) in the `modes_config` setting
    /// row (`EstateSettingKeys.modesConfig`). AriaMcpKit reads it
    /// once at session start and applies it to `ModeSessionState` (overriding
    /// the spec defaults). An absent key leaves `ModeSessionState` at its
    /// defaults (`stickyEnabled = true`, `coachingCalls = 25`).
    ///
    /// The user (or a configuration tool) owns this value; AriaMcpKit only
    /// reads it — never computes or overrides it.
    ///
    /// - Parameters:
    ///   - config: the modes config to store.
    ///   - handle: the estate handle returned by `open` or `provision`.
    ///   - now: stamps the row's `updated_at`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionModesConfig(
        _ config: ModesManifest, for handle: EstateHandle, now: Date
    ) async throws {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        let table = try preferenceTable(for: handle)
        do {
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.sortedKeys]
            let data = try encoder.encode(config)
            try await table.setSetting(
                GeniusLocusKit.modesConfigKey, to: String(decoding: data, as: UTF8.self), now: now)
        } catch {
            throw remap(
                verb: "provisionModesConfig",
                estateID: handle.estateUUID.uuidString,
                error: error)
        }
    }

    /// Read back the modes-preference config from the preferences table, or
    /// `.default` (stickyEnabled = true, coachingCalls = 25) when the estate
    /// carries none. Malformed JSON or an unreadable row also falls back to
    /// `.default`, so a bad value never breaks session initialization.
    /// AriaMcpKit reads it once per session through this method.
    ///
    /// - Parameter handle: the estate handle returned by `open` or `provision`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionedModesConfig(for handle: EstateHandle) async throws -> ModesManifest {
        let table = try preferenceTable(for: handle)
        guard let json = try? await table.setting(GeniusLocusKit.modesConfigKey),
              let data = json.data(using: .utf8),
              let config = try? JSONDecoder().decode(ModesManifest.self, from: data)
        else { return .default }
        return config
    }
}
