// StorageObserver+DirtyChain.swift
//
// Default dirty-chain stream for StorageObserver conformers.

import Foundation

public extension StorageObserver {
    /// Default: returns an immediately-finished stream. Observers that
    /// support hash-on-write override this to deliver live events.
    func observeDirtyChain() -> AsyncStream<DirtyChainEvent> {
        AsyncStream { $0.finish() }
    }
}
