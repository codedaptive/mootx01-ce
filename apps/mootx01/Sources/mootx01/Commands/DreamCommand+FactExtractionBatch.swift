// DreamCommand+FactExtractionBatch.swift
//
// DreamCommand.payFactExtractionBatch: the dreaming entry's one bounded
// fact-extraction batch.

#if os(macOS)
import Foundation
import FactExtractionKit
import GeniusLocusKit

extension DreamCommand {
    /// Activates `extractor` and pays one bounded fact-extraction batch, then logs the batch status.
    /// A refused duty stamp passes up as `DreamDutyRefusal`; GLK's `estateNotOpen` logs the
    /// closed-estate line and ends the run with `ExitCode.failure`; any other error logs a warning
    /// and returns, so the pass goes on to the lattice batch.
    static func payFactExtractionBatch(
        _ extractor: any FactExtractor, kit: GeniusLocusKit, handle: EstateHandle, now: Date,
        log: (String) -> Void
    ) async throws {
        let spec = extractor.spec
        let recipeID = "\(spec.providerID):\(spec.modelID):\(spec.modelVersion)"
        do {
            _ = try await kit.activateFactExtractor(
                extractor, recipeID: recipeID, for: handle)
            var settled = 0
            try await DreamDutyRefusal.passUp(.factExtraction) {
                _ = try await kit.enqueueDuty(.factExtraction, in: handle, now: now)
                settled = try await kit.drainDuty(.factExtraction, in: handle, now: now).unitsPaid
            }
            let state = try await kit.factExtractionWorkStatus(handle, now: now)
            log(
                "mootx01 dream: fact extraction batch complete — " +
                "\(settled) source(s) settled; \(state.detail)")
        } catch let refusal as DreamDutyRefusal {
            throw refusal
        } catch {
            try stopIfEstateClosed(error, step: "fact extraction cycle", log: log)
            log("mootx01 dream warning: fact extraction cycle failed: \(error)")
        }
    }
}
#endif
