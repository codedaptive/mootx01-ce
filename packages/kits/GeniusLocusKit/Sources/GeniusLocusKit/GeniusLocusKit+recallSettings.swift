// GeniusLocusKit+recallSettings.swift — GeniusLocusKit
//
// The kit's recall settings in force, and the install, read and write of the
// installed estate's rows (RecallSettings.swift).
//
import CorpusKit
import Foundation

public extension GeniusLocusKit {

    /// The recall settings in force (`RecallSettings.unset` until a host
    /// installs or sets them, and again after `close` of the estate whose
    /// settings are installed).
    var recallSettings: RecallSettings { recallSettingsState }

    /// Install `settings` in memory, without persisting them: tests, and hosts
    /// that hold no estate.
    func setRecallSettings(_ settings: RecallSettings) {
        recallSettingsState = settings
    }

    /// Read the settings of the estate `handle` names and install them; that
    /// estate is where `setRecallEffort` / `setCandidatePick` write from then
    /// on. A refused row leaves the settings unset (low, score) and is
    /// rethrown so the host reports it.
    func installRecallSettings(for handle: EstateHandle) async throws {
        let table = try preferenceTable(for: handle)
        recallSettingsHandle = handle
        do {
            recallSettingsState = try await RecallSettings.read(from: table)
        } catch {
            recallSettingsState = .unset
            throw error
        }
    }

    /// The settings the installed estate's rows hold now, which a command run
    /// since serve start may have changed: nil when no estate is installed
    /// or the installed estate was closed.
    ///
    /// - Throws: the reader's refusal, or the storage error.
    func persistedRecallSettings() async throws -> RecallSettings? {
        guard let handle = recallSettingsHandle else { return nil }
        return try await RecallSettings.read(from: try preferenceTable(for: handle))
    }

    /// Persist `effort` and install it on the running kit, then return the
    /// settings read back from the rows. `now` stamps the row.
    ///
    /// - Throws: `RecallSettingsError.notPersisted` when no estate was
    ///   installed or the installed estate was closed; the other row's refusal (nothing written) or the storage
    ///   error otherwise. On a throw the kit's settings are unchanged.
    func setRecallEffort(_ effort: CrossEncoderEffort, now: Date) async throws -> RecallSettings {
        guard let handle = recallSettingsHandle else { throw RecallSettingsError.notPersisted }
        let confirmed = try await RecallSettings.write(effort: effort, to: try preferenceTable(for: handle), now: now)
        recallSettingsState = confirmed
        return confirmed
    }

    /// Persist `pick` and install it, as `setRecallEffort(_:now:)`.
    func setCandidatePick(_ pick: CrossEncoderCandidatePick, now: Date) async throws -> RecallSettings {
        guard let handle = recallSettingsHandle else { throw RecallSettingsError.notPersisted }
        let confirmed = try await RecallSettings.write(candidatePick: pick, to: try preferenceTable(for: handle), now: now)
        recallSettingsState = confirmed
        return confirmed
    }
}
