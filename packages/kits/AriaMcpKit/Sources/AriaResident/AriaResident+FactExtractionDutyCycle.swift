// AriaResident+FactExtractionDutyCycle.swift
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
import Synchronization
import VaultKit

extension AriaResident {
    /// One fact-extraction duty-worker cycle. The duty worker an
    /// `EstateHost` runs for `.factExtraction` is a SECOND driver of
    /// `.factExtraction`, independent of the `FactExtractionSignal` the
    /// preference-reconciliation loop manages. Turning the preference off
    /// tears down the signal but not this loop, so this function reads the
    /// live `fact_extraction` preference fresh every cycle:
    ///
    /// - `.off`: detach the runtime extractor via `unregisterFactExtractor`
    ///   (the off-edge action — `dutyDebt(.factExtraction)` gates on the
    ///   extractor being registered, so detaching also stops the debt count
    ///   itself, not merely this call site) and enqueue/drain nothing.
    /// - otherwise: the ordinary enqueue-then-drain pass every other duty in
    ///   `EstateHost` duty worker already runs.
    ///
    /// An estate that is not open (closed, never opened or mid-close) throws
    /// `estateNotOpen` from whichever throwing call below reaches it first
    /// (`provisionedPreference`, `enqueueDuty`, `drainDuty`); the worker ends
    /// on it.
    ///
    /// Returns `nil` when the cycle was skipped (preference off), so a
    /// caller/test can distinguish "skipped" from "ran and found no work".
    @discardableResult
    static func runFactExtractionDutyCycle(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async throws -> DutyDrainReport? {
        let setting = try await kit.provisionedPreference(.factExtraction, for: handle)
        guard setting != .off else {
            await kit.unregisterFactExtractor(for: handle)
            return nil
        }
        _ = try await kit.enqueueDuty(.factExtraction, in: handle, now: now)
        return try await kit.drainDuty(.factExtraction, in: handle, now: now)
    }
}
