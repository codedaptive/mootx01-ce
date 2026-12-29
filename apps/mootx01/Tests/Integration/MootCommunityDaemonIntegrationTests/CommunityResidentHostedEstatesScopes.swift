// CommunityResidentHostedEstatesScopes.swift
//
// The roster recorder, the scratch estate, the started resident, and the scoped runs of a
// started resident and of the reference server.
// Shared by the CommunityResidentHostedEstatesTests files.

#if canImport(Security)
import Testing
import Foundation
#if canImport(Darwin)
import Darwin
#endif
import GeniusLocusKit
import AriaResident
import MootDaemonProvider
@testable import AriaMCP
@testable import MootCommunityDaemon
import ServingLib

// MARK: - Roster observation

/// Records the roster the runner hands its `serve` closure. Read by the test after
/// the first reply, which the shipped server can only send once the roster is set.
actor RosterRecorder {
    private(set) var roster: [EstateHostStatus] = []

    func record(_ roster: [EstateHostStatus]) {
        self.roster = roster
    }
}

// MARK: - Scratch estate

/// A transient catalog record over a scratch directory, set up the way
/// CommunityModelRuntimeTests sets its estate up.
struct HostedScratch {
    let directory: URL

    init() throws {
        directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("community-resident-hosted-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700])
    }

    var record: EstateRecord {
        EstateRecord(name: directory.lastPathComponent, directory: directory, kind: .transient)
    }

    /// Duty settings the runtime configuration reads from `config.json`. Fact
    /// extraction is also switched off in the estate's preference.
    func writeSettings(batch: Int, cadence: Int) throws {
        let data = try JSONSerialization.data(withJSONObject: [
            "duties": ["fact_extraction_batch": batch, "fact_extraction_cadence_seconds": cadence]
        ])
        let path = directory.appendingPathComponent("config.json")
        try data.write(to: path, options: .atomic)
        try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: path.path)
    }

    func remove() { try? FileManager.default.removeItem(at: directory) }
}

// MARK: - Resident under test

/// A resident running through the shipped composition, with what the tests read from it.
struct HostedResident {
    let host: CommunityEstateHost
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let port: UInt16
    let auth: FirstPartyAuthServer
    let descriptor: FirstPartyDescriptor
    let recorder: RosterRecorder
    let serving: Task<Void, any Error>

    /// Cancel the runner, wait for it to return, then close the host.
    func stop() async throws {
        serving.cancel()
        _ = await serving.result
        try await host.closeEstate()
    }
}

/// Run `body` against a started resident, then tear the resident down whether the
/// body passed or threw. The scratch directory is removed on the way out.
func withHostedResident<T>(
    _ body: (HostedResident) async throws -> T
) async throws -> T {
    let scratch = try HostedScratch()
    defer { scratch.remove() }
    let kit = GeniusLocusKit()
    let host = CommunityEstateHost(record: scratch.record, kit: kit,
        ownerIdentifier: "community-resident-hosted-test")
    _ = try await host.openEstate()
    let resident: HostedResident
    do {
        resident = try await startHostedResident(host: host, kit: kit, scratch: scratch)
    } catch {
        try? await host.closeEstate()
        throw error
    }
    let outcome: Result<T, any Error>
    do {
        outcome = .success(try await body(resident))
    } catch {
        outcome = .failure(error)
    }
    try await resident.stop()
    return try outcome.get()
}

/// A tooling HTTPServer over `handle` with `roster`: the reference the first-party
/// listing is held to. Cancelled and awaited when `body` returns.
func withReferenceServer<T>(
    kit: GeniusLocusKit,
    handle: EstateHandle,
    roster: [EstateHostStatus],
    _ body: (UInt16) async throws -> T
) async throws -> T {
    let server = HTTPServer(
        dispatcher: ARIA_MCPDispatcher(
            info: ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "1.1.0"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        ),
        port: 0,
        firstPartyAuth: nil,
        estateHosts: roster
    )
    let bound = try server.bind()
    let serving = Task { await server.serve(withFD: bound.fd) }
    let outcome: Result<T, any Error>
    do {
        outcome = .success(try await body(bound.port))
    } catch {
        outcome = .failure(error)
    }
    serving.cancel()
    await serving.value
    return try outcome.get()
}
#endif
