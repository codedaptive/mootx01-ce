// CommunityEstateLifecycleCoordinator+CreateOpen.swift
// The estate_create and estate_open endpoints (CORE-03); neither creates a replacement estate (CORE-01).

import Foundation
import MootProductIdentity
import OSLog
import MootDaemonProvider
import LocusKit
import AriaMCP
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.EstateLifecycle")

extension CommunityEstateLifecycleCoordinator {

    // MARK: - Endpoint: create

    /// Create the estate.
    ///
    /// Permitted ONLY when inspect returns `needsCreation`. A non-empty path
    /// is never permission to create a replacement (CORE-01 verbatim).
    ///
    /// On success:
    ///   - Opens the estate via CommunityEstateHost (which creates the file via LocusKit).
    ///   - Writes estate-metadata.json with the caller-supplied name.
    ///   - Returns `ready{receipt}`.
    ///
    /// On guard failure (estate already exists): `blocked{reason: "action-refused"}`.
    public func create(name: String) async -> JSONValue {
        // Guard: only proceed when the estate does not exist.
        // An existing file — even a corrupt one — is NOT permission to overwrite.
        guard !FileManager.default.fileExists(atPath: estateURL.path) else {
            log.error("create refused: estate file already exists at \(self.estateURL.lastPathComponent, privacy: .public)")
            return LifecycleMCPResponse.wrap(LifecycleStateBuilder.blocked(reason: "action-refused"))
        }

        // Open the estate through the shared host. On a fresh record the host
        // creates the file, seeds the schema, and seeds the manifest UUID.
        let proof: EstateReadyProof
        do {
            proof = try await host.openEstate()
        } catch {
            if let refusal = refusalState(for: error, estateID: "00000000-0000-0000-0000-000000000000") {
                return LifecycleMCPResponse.wrap(refusal)
            }
            // Opening failed immediately after creating — extremely unusual
            // (disk full, permissions, concurrent racing writer). Report as corrupt
            // rather than silently ignoring: the file may exist in a partial state.
            let diagnosis = classifyOpenError(error)
            log.error("create: open failed immediately: \(diagnosis, privacy: .public)")
            // Minimal summary: no estate UUID is known yet.
            let fakeEstate = EstateSummaryData(id: UUID().uuidString.lowercased(), name: name, schemaVersion: "1.1")
            return LifecycleMCPResponse.wrap(LifecycleStateBuilder.corrupt(
                estate: fakeEstate,
                diagnosis: diagnosis,
                choices: defaultRecoveryChoices()
            ))
        }

        // Write metadata sidecar.
        let receiptID = UUID().uuidString.lowercased()
        let metadata = EstateMetadata(
            name: name,
            schemaVersion: "1.1",  // community 1.1 contract schema version label
            receiptID: receiptID
        )
        writeMetadata(metadata)

        let estateSummary = EstateSummaryData(
            id: proof.estateIdentifier.uuidString.lowercased(),
            name: name,
            schemaVersion: "1.1"
        )
        log.debug("create: estate created uuid=\(proof.estateIdentifier, privacy: .public)")
        return LifecycleMCPResponse.wrap(LifecycleStateBuilder.ready(
            estate: estateSummary,
            receiptID: receiptID
        ))
    }

    // MARK: - Endpoint: open

    /// Open an estate identified by its UUID.
    ///
    /// Returns `ready` when the estate exists and its UUID matches `estateID`.
    /// Returns `blocked{reason: "estate-missing"}` when the estate is absent or
    /// the UUID does not match (fail-closed: no existence oracle for foreign paths).
    public func open(estateID: UUID) async -> JSONValue {
        guard FileManager.default.fileExists(atPath: estateURL.path) else {
            return LifecycleMCPResponse.wrap(LifecycleStateBuilder.blocked(reason: "estate-missing"))
        }

        let proof: EstateReadyProof
        do {
            proof = try await host.openEstate()
        } catch {
            if let refusal = refusalState(for: error, estateID: estateID.uuidString.lowercased()) {
                return LifecycleMCPResponse.wrap(refusal)
            }
            let diagnosis = classifyOpenError(error)
            let metadata = readMetadata()
            let fakeEstate = EstateSummaryData(
                id: estateID.uuidString.lowercased(),
                name: metadata?.name ?? "Unknown",
                schemaVersion: metadata?.schemaVersion ?? "1.1"
            )
            return LifecycleMCPResponse.wrap(LifecycleStateBuilder.corrupt(
                estate: fakeEstate,
                diagnosis: diagnosis,
                choices: defaultRecoveryChoices()
            ))
        }

        // UUID match check: requested estateID must equal the estate's actual UUID.
        // Mismatch → estate-missing (not a UUID oracle for the estate's real ID).
        guard proof.estateIdentifier == estateID else {
            return LifecycleMCPResponse.wrap(LifecycleStateBuilder.blocked(reason: "estate-missing"))
        }

        let metadata = readMetadata()
        let estateSummary = EstateSummaryData(
            id: proof.estateIdentifier.uuidString.lowercased(),
            name: metadata?.name ?? "Community Estate",
            schemaVersion: metadata?.schemaVersion ?? "1.1"
        )
        let receiptID = metadata?.receiptID ?? UUID().uuidString.lowercased()
        return LifecycleMCPResponse.wrap(LifecycleStateBuilder.ready(
            estate: estateSummary,
            receiptID: receiptID
        ))
    }
}
