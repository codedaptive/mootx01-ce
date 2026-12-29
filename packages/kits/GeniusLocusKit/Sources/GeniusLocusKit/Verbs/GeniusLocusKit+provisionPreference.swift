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
    /// Provision a USER-OWNED estate preference: stored as the value's plain
    /// string in the preferences table's setting row named `key.rawValue`.
    ///
    /// The user or an operator tool sets this value;
    /// `provisionedPreference(_:for:)` reads it back.
    ///
    /// An absent row reads as `key.defaultValue` (see `provisionedPreference`):
    /// `.on` for the five seeded switches, `.off` for `fact_extraction` and the
    /// two chest switches, `.nuextract` for `fact_extractor`. Seeding capsules
    /// write `"on"` for the five and `"off"` for `fact_extraction` on every
    /// populated estate so the row is physically present and a
    /// later change to the default cannot silently flip an estate already in use.
    ///
    /// - Parameters:
    ///   - key: the preference to store.
    ///   - value: the value to store; must be in `key.allowedValues`.
    ///   - handle: the estate handle returned by `open` or `provision`.
    ///   - now: stamps the row's `updated_at`.
    /// - Throws: `GeniusLocusKitError.invalidManifest` if `value` is not in
    ///   `key.allowedValues`; `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionPreference(
        _ key: EstatePreferenceKey, _ value: EstatePreferenceValue, for handle: EstateHandle, now: Date
    ) async throws {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        guard key.allowedValues.contains(value) else {
            let allowed = key.allowedValues.map(\.rawValue).joined(separator: ", ")
            throw GeniusLocusKitError.invalidManifest(
                key: key.rawValue,
                detail: "value '\(value.rawValue)' is not allowed for '\(key.rawValue)'; allowed: \(allowed)")
        }
        let table = try preferenceTable(for: handle)
        do {
            // The value is a plain string — the rawValue of the enum.
            // No JSON encoding needed; the reader uses rawValue init.
            try await table.setSetting(key.rawValue, to: value.rawValue, now: now)
        } catch {
            throw remap(
                verb: "provisionPreference",
                estateID: handle.estateUUID.uuidString,
                error: error)
        }
    }

    /// Read back a provisioned estate preference, or `key.defaultValue` when
    /// the estate carries none.
    ///
    /// Absent key, unrecognised string, value outside `key.allowedValues`, or
    /// storage error each return `key.defaultValue` (fail-quiet). For the five
    /// seeded switches the default is `.on`, for `fact_extraction` and the two
    /// chest switches `.off`,
    /// for `fact_extractor` `.nuextract`. Use `provisionPreference(_:_:for:now:)`
    /// to write.
    ///
    /// - Parameters:
    ///   - key: the preference to read.
    ///   - handle: the estate handle returned by `open` or `provision`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionedPreference(
        _ key: EstatePreferenceKey, for handle: EstateHandle
    ) async throws -> EstatePreferenceValue {
        let table = try preferenceTable(for: handle)
        // setting(_:) returns nil when the row is absent → key.defaultValue.
        // An unrecognised string returns nil from rawValue init → key.defaultValue.
        // A value not in key.allowedValues (e.g. reading on/off for fact_extractor) → key.defaultValue.
        guard let raw = try? await table.setting(key.rawValue),
              let value = EstatePreferenceValue(rawValue: raw),
              key.allowedValues.contains(value)
        else { return key.defaultValue }
        return value
    }
}
