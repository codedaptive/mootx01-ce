import Foundation
import PersistenceKit

public extension Estate {
    func installSourceMutationObserver(backing: any Storage,
        observer: (any DrawerSourceMutationObserver)?) async -> Bool {
        await store.installSourceMutationObserver(backing: backing, observer: observer)
    }
    var hasSourceMutationObserver: Bool { get async { await store.hasSourceMutationObserver } }
}
