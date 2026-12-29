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
    /// The setting key the fact confidence floor is stored under in the
    /// preferences table (`EstateSettingKeys.factConfidenceFloor`).
    static let factConfidenceFloorKey = EstateSettingKeys.factConfidenceFloor

    /// Set the estate-wide fact confidence floor: an
    /// extracted fact whose confidence is below it is not stored. Stored as
    /// `factConfidenceFloorText(floor)` in the preferences table's
    /// `fact_confidence_floor` setting row, `now` stamping it. Takes effect at
    /// the next extraction batch and never touches facts already stored.
    ///
    /// - Throws: `GeniusLocusKitError.invalidManifest` when `floor` is not a
    ///   finite number in [0, 1]; `GeniusLocusKitError.estateNotOpen` if
    ///   `handle` is stale.
    func provisionFactConfidenceFloor(_ floor: Double, for handle: EstateHandle, now: Date) async throws {
        do { _ = try FactConfidenceFloor.validated(floor) } catch {
            throw GeniusLocusKitError.invalidManifest(key: Self.factConfidenceFloorKey,
                detail: "value '\(floor)' is not a number in [0, 1]")
        }
        let table = try preferenceTable(for: handle)
        do {
            try await table.setSetting(Self.factConfidenceFloorKey, to: Self.factConfidenceFloorText(floor), now: now)
        } catch {
            throw remap(verb: "provisionFactConfidenceFloor", estateID: handle.estateUUID.uuidString, error: error)
        }
    }

    /// The estate's fact confidence floor, or `FactConfidenceFloor.defaultValue`
    /// (0) when none is set. Fail-quiet like `provisionedPreference`: an
    /// unreadable key, a value that does not parse, or one outside [0, 1]
    /// reads as the default.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionedFactConfidenceFloor(for handle: EstateHandle) async throws -> Double {
        try await storedFactConfidenceFloor(for: handle) ?? FactConfidenceFloor.defaultValue
    }

    /// The estate's fact confidence floor as the preferences table holds it:
    /// nil when the row is absent (the floor is unset, so the active extractor's
    /// `defaultConfidenceFloor`, a judge package's `default_cut`, applies
    /// before the default), else the stored value. A row that is present but
    /// unreadable, unparseable or outside [0, 1] counts as set and reads as
    /// `FactConfidenceFloor.defaultValue`, fail-quiet as
    /// `provisionedFactConfidenceFloor`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func storedFactConfidenceFloor(for handle: EstateHandle) async throws -> Double? {
        let table = try preferenceTable(for: handle)
        let raw: String?
        do { raw = try await table.setting(Self.factConfidenceFloorKey) } catch { return FactConfidenceFloor.defaultValue }
        guard let raw else { return nil }
        guard let value = Double(raw), let floor = try? FactConfidenceFloor.validated(value) else {
            return FactConfidenceFloor.defaultValue
        }
        return floor
    }

    /// The text a floor is stored and shown as: Swift's shortest round-trip
    /// form (`0.0`, `0.5`, `1.0`, `1e-05`).
    static func factConfidenceFloorText(_ floor: Double) -> String { String(floor) }
}
