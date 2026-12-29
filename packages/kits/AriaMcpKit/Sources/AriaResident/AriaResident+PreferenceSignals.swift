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
    static func reconcilePreferenceSignal(
        name: String,
        enabled: Bool,
        ids: inout [String: SignalID],
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date,
        makeSpec: () async -> SignalSpec?
    ) async throws {
        if !enabled, let id = ids[name] {
            _ = try await kit.signalUnregister(id, in: handle)
            ids.removeValue(forKey: name)
        } else if enabled, ids[name] == nil, let spec = await makeSpec() {
            ids[name] = try await kit.registerStandingSignal(spec, in: handle, now: now)
        }
    }

    static func failClosedPreferenceSignals(
        names: [String],
        ids: inout [String: SignalID],
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date,
        secret: String?
    ) async {
        for name in names {
            do {
                try await reconcilePreferenceSignal(
                    name: name, enabled: false, ids: &ids,
                    kit: kit, handle: handle, now: now
                ) { nil }
            } catch {
                Logging.stderr.log(
                    "AriaResident failed to unregister managed signal \(name); will retry: \(redactPostgresSecrets("\(error)", connectionString: secret))")
            }
        }
    }
}
