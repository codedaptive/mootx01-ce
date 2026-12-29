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
    // MARK: - typed tunnel capture and settlement

    /// File one typed tunnel through the mounted estate addressed by `handle`.
    /// LocusKit stamps the tunnel with the caller's instant; GLK contributes
    /// the stale/quiesced handle gate.
    ///
    /// - Parameter now: The caller's filing instant for the tunnel and its capture events.
    @discardableResult
    func captureTunnel(_ handle: EstateHandle, _ frame: TunnelCaptureFrame, now: Date) async throws -> Tunnel {
        try requireMounted(handle, verb: "captureTunnel")
        let estate = try estate(for: handle)
        do {
            return try await estate.capture(frame, now: now)
        } catch {
            throw remap(verb: "captureTunnel", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
