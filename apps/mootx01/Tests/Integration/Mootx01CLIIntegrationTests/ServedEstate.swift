// ServedEstate.swift
//
// The estate record a resident serve's transport seam is handed, as `MountSkipServe.run`
// records it. Swift port.

#if os(macOS)
import Foundation

/// One estate a serve handed its resident transport: the manifest name and the estate UUID.
struct ServedEstate: Equatable, Sendable {
    let name: String
    let uuid: UUID
}
#endif
