// EstateHostStatus.swift
//
// The roster the admin listing reads: one status per EstateHost in this serve.
// AriaResident builds the statuses and AriaMCP reads them, because AriaMCP
// cannot import AriaResident. The duty state is a closure, not a stored value,
// so each read asks the host what it is doing now rather than what it was when
// the roster was built.

import GeniusLocusKit

/// One EstateHost's entry in the roster: the estate it serves and a live read of
/// its duty state.
public struct EstateHostStatus: Sendable {
    /// The estate the host serves. It keeps the name after the host closes the
    /// estate, so the listing can still name a closed mount.
    public let handle: EstateHandle

    private let readDutyState: @Sendable () -> EstateDutyState

    /// - Parameters:
    ///   - handle: the estate the host serves.
    ///   - dutyState: reads the host's current duty state. Called on every
    ///     listing, from any thread, so it must not await or block on the host.
    public init(handle: EstateHandle, dutyState: @escaping @Sendable () -> EstateDutyState) {
        self.handle = handle
        self.readDutyState = dutyState
    }

    /// The host's duty state at the moment of the read.
    public var dutyState: EstateDutyState {
        readDutyState()
    }
}
