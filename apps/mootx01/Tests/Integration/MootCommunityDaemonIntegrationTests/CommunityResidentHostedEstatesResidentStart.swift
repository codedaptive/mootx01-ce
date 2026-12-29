// CommunityResidentHostedEstatesResidentStart.swift
//
// The fixed clock and signed descriptor, and the resident started through the shipped composition.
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

/// The fixed clock the lane reads. The descriptor is published just before it.
private let hostedClockSeconds: UInt64 = 1_766_000_100

// MARK: - First-party lane fixtures

private func signedDescriptor(estateID: UUID) -> FirstPartyDescriptor {
    var descriptor = FirstPartyDescriptor(
        schemaVersion: FirstPartyAuthProtocol.descriptorSchemaVersion,
        providerIdentifier: ServingProfile.mootx01.providerIdentifier,
        serviceIdentifier: ServingProfile.mootx01.serviceIdentifier,
        endpoint: ServingProfile.mootx01.endpoint,
        authProtocol: FirstPartyAuthProtocol.authProtocolIdentifier,
        authKeyIdentifier: ServingProfile.mootx01.authKeyIdentifier,
        publishedAt: 1_766_000_000,
        instanceIdentifier: hostedInstanceID,
        estateIdentifier: estateID,
        binaryVersion: "1.1.0",
        contractRevision: FirstPartyAuthProtocol.contractRevision,
        mcpProtocolVersion: FirstPartyAuthProtocol.mcpProtocolVersion,
        capabilities: [ServingProfile.mootx01.serviceIdentifier],
        credentialGeneration: 1,
        descriptorGeneration: 1,
        descriptorMAC: []
    )
    descriptor.descriptorMAC = ProviderVersionVector.schema3MAC(
        descriptor: descriptor,
        vector: ProviderVersionVector.current,
        installationRoot: hostedTestRoot,
        profile: .mootx01
    )
    return descriptor
}

/// Build the community-only resident the way runProduction does, then run the shipped
/// `serve` closure under the runner. Returns once the runner task is started.
func startHostedResident(
    host: CommunityEstateHost,
    kit: GeniusLocusKit,
    scratch: HostedScratch
) async throws -> HostedResident {
    let handle = try await host.handle()
    try await kit.provisionPreference(.factExtraction, .off, for: handle,
        now: Date(timeIntervalSince1970: 1_700_000_000))
    try scratch.writeSettings(batch: 2, cadence: 600)
    var config = try await CommunityResidentMain.modelRuntimeConfiguration(host: host,
        settingsDirectory: scratch.directory,
        executableURL: scratch.directory.appendingPathComponent("not-an-executable"))
    // Port 0 and slow loops: the test drives the lane, not the background duties.
    config.port = 0
    config.brainTickMs = 60_000
    config.monitoringPollMs = 60_000
    let runtimeConfig = config

    // The community-only dispatcher, as runProduction builds it: the shared
    // composition with slow poll intervals, and no tooling.
    let communityDispatch = try await CommunityResidentMain.makeCommunityDispatch(
        host: host,
        layoutURL: scratch.directory,
        state: CommunityProviderState(instanceIdentifier: hostedInstanceID, estateIdentifier: handle.estateUUID),
        obsidianWatcherPollSeconds: 600,
        obsidianEstatePollSeconds: 3600,
        obsidianHealthCheckSeconds: 600
    )
    let dispatcher = ARIA_MCPDispatcher(
        info: ARIA_MCPDispatcher.ServerInfo(name: CommunityResidentMain.dispatcherServerName, version: "1.1.0"),
        communityHandler: communityDispatch
    )

    // Step 1 of runProduction: pre-bind the listener before the auth server is built.
    // Port 0 lets the OS pick a free port so parallel runs do not collide on 4242.
    let preBound = try HTTPServer(dispatcher: dispatcher, port: 0, firstPartyAuth: nil).bind()

    let descriptor = signedDescriptor(estateID: handle.estateUUID)
    let auth = FirstPartyAuthServer(
        rootProvider: FixedFirstPartyRootProvider(root: hostedTestRoot),
        descriptor: descriptor,
        serverName: CommunityResidentMain.dispatcherServerName,
        now: { hostedClockSeconds },
        randomBytes: { count in (0..<count).map { UInt8($0 & 0xFF) } }
    )

    // The closure under test. The wrapper only records the roster the runner passes
    // in, then calls the shipped closure with it.
    let shipped = CommunityResidentMain.residentServe(
        dispatcher: dispatcher,
        port: preBound.port,
        firstPartyAuth: auth,
        applicationService: nil,
        estateKit: kit,
        listenFD: preBound.fd
    )
    let recorder = RosterRecorder()
    let serving = Task {
        try await AriaResident.runResidentDaemon(
            dispatcher: dispatcher,
            kit: kit,
            handle: handle,
            config: runtimeConfig,
            now: Date(timeIntervalSince1970: 1_767_225_600),
            connectionSecret: nil,
            serve: { roster in
                await recorder.record(roster)
                try await ResidentLivenessExit.withInstaller({ _ in true }) { try await shipped(roster) }
            }
        )
    }
    return HostedResident(
        host: host, kit: kit, handle: handle, port: preBound.port, auth: auth,
        descriptor: descriptor, recorder: recorder, serving: serving
    )
}
#endif
