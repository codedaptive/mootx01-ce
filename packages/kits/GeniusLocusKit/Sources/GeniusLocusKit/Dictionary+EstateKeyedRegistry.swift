import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Close-path completeness audit

extension Dictionary: EstateKeyedRegistry where Key == EstateHandle {
    internal func holdsEntry(for handle: EstateHandle) -> Bool {
        self[handle] != nil
    }
}
