import Foundation
import MootProductIdentity
import AriaMCP
import CognitionKit
import LatticeLib
import FactExtractionKit
import GeniusLocusKit
import NeuronKit
import ObserverSink
import IntellectusLib
import OSLog
import PersistenceKit
import Synchronization
import VaultKit

extension AriaResident {
    // MARK: - Fact-extraction activation

    /// Declared batch size for Signal 14. No code reads it, so the batch is not
    /// capped by this value.
    static let factExtractionBatchLimit = 16

    /// Decide whether Signal 14 (fact-extraction) runs live and, if so, activate
    /// the extractor. Returns the live cycle closure when activation succeeds,
    /// or `nil` when the signal should remain inert.
    ///
    /// All three cases are resolved here so the daemon path and the test suite
    /// drive exactly the same logic:
    ///
    /// - `.off`: the operator has disabled extraction; the signal stays inert.
    /// - `.on`, extractor `nil`: no extractor was provisioned (model assets
    ///   absent or unavailable); the signal stays inert. This is the common
    ///   case in a fresh install that carries no CoreAI asset. Logged, not fatal.
    /// - `.on`, extractor non-nil: activate the recipe, wire the live cycle.
    ///
    /// The recipe ID is derived from the extractor's own spec so that changing
    /// the model clears bit-28 debt estate-wide:
    ///   `"\(providerID):\(modelID):\(modelVersion)"`
    /// The three-field form is fixed: changing it changes the recipe key.
    ///
    /// - Parameters:
    ///   - setting: The estate's `fact_extraction` setting.
    ///   - extractor: The extractor resolved by the caller, or `nil` if absent.
    ///   - kit: The running GeniusLocusKit coordinator.
    ///   - handle: The open estate.
    /// - Returns: A live cycle closure, or `nil` when the signal stays inert.
    static func resolveFactExtractionCycle(
        setting: EstatePreferenceValue,
        extractor: (any FactExtractor)?,
        qualification: (any FactQualifier, FactQualificationPolicy, String?)? = nil,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        secret: String?
    ) async -> (@Sendable (Date) async throws -> Int)? {
        guard setting == .on else {
            return nil
        }
        guard let extractor else {
                Logging.stderr.log(
                    "AriaResident fact extraction: setting=on but no extractor is available, " +
                    "so signal 14 is inactive")
                return nil
        }
        let spec = extractor.spec
        let recipeID = "\(spec.providerID):\(spec.modelID):\(spec.modelVersion)"
        do {
            let cleared = try await kit.activateFactExtractor(
                extractor, recipeID: recipeID, for: handle)
            if let qualification {
                try await kit.activateFactQualifier(qualification.0, policy: qualification.1,
                    languageHint: qualification.2, for: handle)
            }
            Logging.stderr.log(
                "AriaResident fact extraction activated: recipe=\(recipeID) " +
                "provider=\(spec.providerID) cleared=\(cleared)")
            return { now in
                try await AriaResident.enqueueSignalDuty(.factExtraction, kit: kit, handle: handle, now: now)
            }
        } catch {
            Logging.stderr.log(
                "AriaResident fact-extraction activation failed: \(redactPostgresSecrets("\(error)", connectionString: secret)). " +
                "Signal 14 will remain inert.")
            return nil
        }
    }

    /// Build the FactExtractionSignal spec for an enabled preference with no
    /// registered signal, calling `factExtractorFactory` fresh rather than reading a
    /// value captured once at daemon start. The reconciliation loop calls it through
    /// `FactExtractionResolveLatch`, once per entry into the enabled-and-unregistered
    /// state (again on the next tick if a built spec then fails to register): after an off-to-on flip (start registers the signal when the estate
    /// has a VectorStore and the registration succeeds), or on the first enabled
    /// tick when start registered none (no VectorStore, or its registration threw)
    /// and either the switch was off at start or start resolved a cycle without
    /// registering it. The factory re-derives
    /// the extractor from the estate's CURRENT `fact_extraction` / `fact_extractor`
    /// preferences, so a model asset staged, or a provider switched, after daemon
    /// start is picked up at that next entry without a restart. When the cycle
    /// resolves to `nil` (`nil` factory, `nil` build result, or a failed
    /// activation), Signal 14 stays inert and the extractor an earlier build
    /// activated is unregistered, so the duty worker drains nothing until a later
    /// build finds one.
    static func makeFactExtractionSpec(
        factExtractorFactory: (@Sendable () async -> (any FactExtractor)?)?,
        factQualifierFactory: (@Sendable () async -> (any FactQualifier, FactQualificationPolicy, String?)?)? = nil,
        cadenceSeconds: TimeInterval,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        secret: String?
    ) async -> SignalSpec? {
        guard let cycle = await resolveFactExtractionCycle(
            setting: .on,
            extractor: await factExtractorFactory?(),
            qualification: await factQualifierFactory?(),
            kit: kit,
            handle: handle,
            secret: secret
        ) else {
            await kit.unregisterFactExtractor(for: handle)
            return nil
        }
        return FactExtractionSignal.spec(
            cadenceSeconds: cadenceSeconds, factExtractionCycle: cycle)
    }
}
