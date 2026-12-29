import Foundation
import GeniusLocusKit
import PersistenceKit

extension EstateManifestRefresh {

    /// The encryption the estate's manifest declares, or nil when there is
    /// no manifest or it is zero-length. If the catalog refuses the read, throw its
    /// `EstateCatalogError` instead of returning nil, as `refresh` does.
    public static func declaredEncryption(_ estate: EstateRecord) throws -> EstateManifest.Encryption? {
        try existingManifest(of: estate)?.encryption
    }
}
