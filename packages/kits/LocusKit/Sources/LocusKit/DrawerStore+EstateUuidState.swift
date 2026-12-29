// DrawerStore+EstateUuidState.swift
//
// The classification of the manifest's `estate_uuid` value at open.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// The classification of the manifest's `estate_uuid` value at open.
    /// `.present` carries a successfully-parsed UUID; `.absent` means the
    /// key was never written (fresh estate). A present-but-malformed value
    /// is NOT a case here — it surfaces as a thrown `corruptStoredValue`
    /// from `classifyEstateUuid`, because conflating corruption with a
    /// fresh estate would mask data loss.
    /// `.present` carries both the parsed UUID (for stamping) and the
    /// raw stored text (for hashing the maker node id). The maker id is
    /// hashed from the raw stored text — identical bytes to what Rust
    /// hashes — so the two ports derive byte-identical node ids.
    enum EstateUuidState {
        case present(uuid: UUID, rawText: String)
        case absent
    }
}
