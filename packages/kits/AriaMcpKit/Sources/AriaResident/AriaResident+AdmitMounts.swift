// AriaResident+AdmitMounts.swift
import Foundation
import MootProductIdentity
import AriaMCP
import CognitionKit
import LatticeLib
import FactExtractionKit
import GeniusLocusKit
import NeuronKit
import ObserverSink
import IntellectusLib
import OSLog
import Synchronization
import VaultKit

extension AriaResident {
    // MARK: - Mount admission

    /// Admits a mount composition before anything starts (R-301): each mount is
    /// checked on its own, and a mount that cannot be served is skipped rather
    /// than refusing the serve.
    ///
    /// - An empty composition admits nothing and skips nothing (the default
    ///   estate alone), whatever the posture.
    /// - `frozen == nil` means the serve posture cannot be read (community-only
    ///   mode has no tool dispatcher), and mounts fail closed there: the whole
    ///   serve is refused.
    /// - A frozen serve is read-only and runs no duty workers, so a mounted
    ///   estate has nothing to do under it: the whole serve is refused.
    /// - Two hosts on one estate would run two governors and two sets of workers
    ///   over the same rows, so a mount that repeats the default estate or an
    ///   earlier admitted mount is skipped; the first occurrence wins. Each skip
    ///   carries the mount's provenance, from which its stderr line is built.
    ///
    /// - Parameters:
    ///   - mounts: The estates to mount next to the default.
    ///   - defaultHandle: The default estate's handle.
    ///   - frozen: Whether the serve posture is frozen; nil when unreadable.
    /// - Returns: The admitted mounts and the skipped ones, each in mount order.
    /// - Throws: `EstateHostError.mountsRefusedNoPosture` or
    ///   `.mountsRefusedFrozen`, only when `mounts` is not empty.
    static func admitMounts(
        _ mounts: [EstateMount],
        defaultHandle: EstateHandle,
        frozen: Bool?
    ) throws -> MountAdmission {
        guard !mounts.isEmpty else { return MountAdmission(admitted: [], skipped: []) }
        guard let frozen else { throw EstateHostError.mountsRefusedNoPosture }
        guard !frozen else { throw EstateHostError.mountsRefusedFrozen }
        var admitted: [EstateMount] = []
        var skipped: [MountSkip] = []
        var seen: Set<UUID> = []
        for mount in mounts {
            let uuid = mount.handle.estateUUID
            if uuid == defaultHandle.estateUUID {
                skipped.append(MountSkip(
                    estateUUID: uuid, provenance: mount.provenance, reason: .defaultEstate))
            } else if !seen.insert(uuid).inserted {
                skipped.append(MountSkip(
                    estateUUID: uuid, provenance: mount.provenance, reason: .repeatsMount))
            } else {
                admitted.append(mount)
            }
        }
        return MountAdmission(admitted: admitted, skipped: skipped)
    }
}
