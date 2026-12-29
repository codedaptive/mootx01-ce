// EstateAdmin+Provision.swift
//
// EstateAdmin's provision verb: a new estate through GLK's substrate creation path.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

extension EstateAdmin {
    // MARK: - Provision

    /// Provision a new estate from a validated admin request.
    ///
    /// - Parameters:
    ///   - request: The provisioning request (wizard / control body).
    ///   - now: The estate's creation instant, floored to whole epoch seconds;
    ///     GLK stamps the new manifest's `created_at` and `last_modified` with it.
    /// - Returns: An `EstateAdminResult` with the new estate's UUID and mount state.
    public func provision(_ request: EstateAdminRequest, now: Date) async throws -> EstateAdminResult {
        // Validate enums and scalar fields BEFORE creating any storage so a bad
        // request never leaves an orphan store on disk.
        guard !request.estateName.isEmpty else {
            throw AdminError.invalidRequest(detail: "estateName must not be empty")
        }
        guard !request.owner.isEmpty else {
            throw AdminError.invalidRequest(detail: "owner must not be empty")
        }
        guard let kind = EstateKind(rawValue: request.kind) else {
            throw AdminError.invalidRequest(detail: "unknown kind '\(request.kind)'")
        }
        guard let backend = EstateBackendKind(rawValue: request.backend) else {
            throw AdminError.invalidRequest(detail: "unknown backend '\(request.backend)'")
        }
        guard let syncMode = SyncMode(rawValue: request.syncMode) else {
            throw AdminError.invalidRequest(detail: "unknown syncMode '\(request.syncMode)'")
        }
        guard request.zoomWindowLow <= request.zoomWindowHigh else {
            throw AdminError.invalidRequest(
                detail: "zoomWindowLow (\(request.zoomWindowLow)) must be <= zoomWindowHigh (\(request.zoomWindowHigh))"
            )
        }
        if backend == .sqlite {
            do { try EstateCatalog.refuseInsideInstallTree(estatesDirectory) }
            catch { throw AdminError.insideInstallTree(refusal: error) }
        }

        let (newDatabase, storage) = try await makeStorage(backend: backend)
        let owner = OwnerCredentials(ownerIdentifier: request.owner)
        let params = EstateProvisionParams(
            estateName: request.estateName,
            kind: kind,
            zoomWindowLow: request.zoomWindowLow,
            zoomWindowHigh: request.zoomWindowHigh,
            frameworkProfile: request.frameworkProfile,
            syncMode: syncMode,
            lifetime: lifetime
        )

        // GLK provision is the substrate creation path (MOOT_MGR_SPEC §16, Provision): check
        // the token against the storage → create → open → wire sub-stores. A token refusal
        // writes nothing to the database. On an encoder, wiring or seeding failure GLK closes
        // the partly wired estate and rethrows. GLK does not remove storage already
        // written, so when provisioning fails the SQLite file made by makeStorage can
        // stay on disk.
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: owner, params: params,
            now: Self.wholeSeconds(now))

        let uuid = handle.estateUUID.uuidString
        hosted[uuid] = Provenance(handle: handle, storage: storage, backend: backend, kind: kind)
        let state = await kit.mountState(for: handle) ?? .mounted
        logger.info("provisioned \(kind.rawValue, privacy: .public) estate \(uuid, privacy: .public) (\(backend.rawValue, privacy: .public))")

        return EstateAdminResult(
            ok: true,
            detail: "provisioned \(kind.rawValue) estate '\(request.estateName)'",
            estateUUID: uuid,
            mountState: state.rawValue
        )
    }

    /// `now` floored to whole epoch seconds. The Rust engine takes
    /// `now` as i64 epoch seconds; without the floor Swift LocusKit would persist
    /// milliseconds and the ports' manifests would differ. Floors the Double rather
    /// than converting to an integer, so a non-finite instant passes through untrapped.
    private static func wholeSeconds(_ now: Date) -> Date {
        let t = now.timeIntervalSince1970
        return t.isFinite ? Date(timeIntervalSince1970: t.rounded(.down)) : now
    }
}
