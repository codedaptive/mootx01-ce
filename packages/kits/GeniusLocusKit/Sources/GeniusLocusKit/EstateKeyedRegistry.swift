import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Close-path completeness audit

/// Reporting seam for the close-path completeness audit: any dictionary keyed
/// by `EstateHandle` can say whether it still holds an entry for a handle,
/// whatever its value type is.
///
/// The conditional conformance below is what makes `residentRegistries(for:)`
/// STRUCTURAL rather than a hand-maintained list. Every per-estate registry on
/// the actor is a `[EstateHandle: …]`, so each one conforms automatically and
/// is enumerated by reflection — a registry added later is audited with no
/// edit to this file or to the test.
internal protocol EstateKeyedRegistry {
    /// Whether this registry still holds an entry for `handle`.
    func holdsEntry(for handle: EstateHandle) -> Bool
}
