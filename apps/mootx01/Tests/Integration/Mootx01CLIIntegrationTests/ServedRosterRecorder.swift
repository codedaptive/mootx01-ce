// ServedRosterRecorder.swift
//
// The roster recorder `MountSkipServe.run` binds into the transport seam. Swift port.

#if os(macOS)
import Foundation

/// Holds the roster the transport seam received. Nil until the transport starts.
final class ServedRosterRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var estates: [ServedEstate]?

    func record(_ served: [ServedEstate]) { lock.withLock { estates = served } }
    var value: [ServedEstate]? { lock.withLock { estates } }
}
#endif
