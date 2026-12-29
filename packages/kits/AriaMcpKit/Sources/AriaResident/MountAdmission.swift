// MountAdmission.swift
import Foundation

/// The result of admitting a mount composition: the mounts that get a host,
/// in mount order, and the ones skipped.
struct MountAdmission: Sendable {
    /// The mounts to serve, in the order given.
    let admitted: [EstateMount]
    /// The mounts skipped, in the order given.
    let skipped: [MountSkip]
}
