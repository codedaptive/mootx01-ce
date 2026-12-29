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
    // MARK: - capture

    /// File a new drawer into the estate addressed by `handle`.
    ///
    /// - Parameter now: The caller's capture instant; stamps the drawer's filed
    ///   time unless the frame carries an explicit `captureDate`. An explicit
    ///   `eventTime` is preserved.
    /// - Returns: the stored `Drawer` with its generated id and all
    ///   bitmap fields populated.
    /// - Throws:
    ///   - `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    ///   - `VerbError` mapped by `remap` on a LocusKit failure, including
    ///     typed discipline refusals.
    func capture(_ handle: EstateHandle, _ frame: CaptureFrame, now: Date) async throws -> Drawer {
        try requireMounted(handle, verb: "capture")
        let estate = try estate(for: handle)
        let drawer: Drawer
        do {
            drawer = try await estate.capture(frame, now: now)
        } catch {
            throw remap(verb: "capture", estateID: handle.estateUUID.uuidString, error: error)
        }
        // SSC facts (contract sheet §6) ride every content write: written
        // right after the row lands and before any encode reads the column,
        // because the corpus adapter composes the BM25 document from it.
        // Every capture path (mode-aware, importers, seeding) funnels through
        // this verb, so this is the one door for the facts write.
        await writeSSCFacts(handle: handle, drawer: drawer, now: now)
        try await foldWingLexiconMutation(handle, previous: nil, current: drawer, now: now)
        return drawer
    }
}
