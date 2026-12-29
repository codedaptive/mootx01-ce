// AdminError.swift

import Foundation
import GeniusLocusKit

// MARK: - AdminError

public enum AdminError: Error, Sendable, Equatable {
    /// A request field failed validation (empty name, bad zoom window, unknown
    /// enum). `detail` names the offending field.
    case invalidRequest(detail: String)
    /// A lifecycle verb named an estate UUID the engine is not hosting.
    case unknownEstate(uuid: String)
    /// A new SQLite estate needs the estates directory's key, and the key cannot be
    /// had: the stored item is unreadable (wrong length, Keychain locked or denied),
    /// the directory holds an encrypted estate and no key (R-78), or the platform has
    /// no Keychain. `detail` carries the key store's own reason. Nothing was created:
    /// no directory, no estate file or manifest and no key, and the stored item is left
    /// as found (R-12). Swift has no such case as Rust's non-atomic key file (MOOT_MGR_SPEC
    /// §16): a Keychain add is atomic, and a duplicate add adopts the existing item.
    case estateKeyUnavailable(detail: String)
    case insideInstallTree(refusal: EstateCatalogError)
}
