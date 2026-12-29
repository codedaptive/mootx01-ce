import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2EstatePingData {
    var json: JSONValue {
        var value: [String: JSONValue] = [
            "estate_id": .string(estateID.uuidString.lowercased()),
            "estate_name": .string(estateName),
            "state": .string(state),
            "build_serial": .string(buildSerial),
        ]
        // Omitted entirely when no skew was detected — never an empty string,
        // never null.  Clients check for presence; absence means no skew.
        if let versionSkewAdvisory { value["version_skew"] = .string(versionSkewAdvisory) }
        // Omitted entirely when the provider is absent or returned nil (up-to-date
        // or feed unreachable).  Clients check for presence; absence means current.
        if let updateAdvisory { value["update_available"] = .string(updateAdvisory) }
        // Omitted entirely under the backstop; presence is the declaration.
        if let lsaRetrainingDegraded { value["lsa_retraining_degraded"] = .string(lsaRetrainingDegraded) }
        return .object(value)
    }
}
