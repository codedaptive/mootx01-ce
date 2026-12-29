import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    /// Read the provisioned door-selection config, or `.default` when the
    /// manifest carries none. Malformed JSON or an unknown scoring string
    /// both degrade to `.default` (scoring = `.matrixAware`) so a bad
    /// provision never breaks recall. The manifest row store is RAM-resident,
    /// so the per-call read is a dictionary hit, not disk I/O.
    func provisionedDoorConfig(estate: LocusKit.Estate) async -> DoorManifest {
        guard let json = try? await estate.meta(key: Self.doorConfigMetaKey),
              let data = json.data(using: .utf8),
              let config = try? JSONDecoder().decode(DoorManifest.self, from: data)
        else { return .default }
        return config
    }
}
