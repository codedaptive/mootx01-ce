// EstateDutyCell.swift
import Foundation
import AriaMCP
import Synchronization

/// The duty state of one `EstateHost`, behind a lock so any thread can read it
/// without awaiting the actor. Written only by the host, at each phase change.
/// Only `EstateHost` uses it: the admin listing sees it through `EstateHostStatus`.
final class EstateDutyCell: Sendable {
    private let state = Mutex(EstateDutyState.notStarted)

    func get() -> EstateDutyState {
        state.withLock { $0 }
    }

    func set(_ value: EstateDutyState) {
        state.withLock { $0 = value }
    }
}
