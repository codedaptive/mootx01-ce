import Foundation
import MootProductIdentity
@_spi(FirstPartyTestRoot) import AriaMCP
import MootDaemonProvider
import MootCommunityDaemon
import PersistenceKit
import PersistenceKitSQLite
import LocusKit
import GeniusLocusKit
import ServingLib

// MARK: - Main async body

func runContractHost() async -> Int32 {
    // First, so nothing else writes to stderr before the probe's fatal line;
    // debug only, like the root, so a release build reads no variable.
    if ContractHostRoot.buildAcceptsEnvironmentRoot,
       let marker = ProcessInfo.processInfo.environment["MOOT_CONTRACT_TEST_GATE_LIVENESS_MARKER"] {
        await GateLivenessProbe.run(marker: URL(fileURLWithPath: marker))
    }

    // ── Resolve the test root (the root is taken only in a debug build) ────────
    let testRoot: [UInt8]
    switch ContractHostRoot.resolve(
        environment: ProcessInfo.processInfo.environment,
        buildAcceptsEnvironmentRoot: ContractHostRoot.buildAcceptsEnvironmentRoot
    ) {
    case .success(let root):
        testRoot = root
    case .failure(.releaseBuild):
        fputs("mootx01-daemon-contract-host: a release build takes no root from the environment; this contract-test host serves only from a debug build\n", stderr)
        return 1
    case .failure(.missing):
        fputs("mootx01-daemon-contract-host: MOOT_CONTRACT_TEST_AUTH_ROOT_HEX not set\n", stderr)
        return 1
    case .failure(.malformed):
        fputs("mootx01-daemon-contract-host: MOOT_CONTRACT_TEST_AUTH_ROOT_HEX must be 64 hex chars\n", stderr)
        return 1
    }

    // ── Read env vars ──────────────────────────────────────────────────────────
    guard let estateDirPath = ProcessInfo.processInfo.environment["MOOT_CONTRACT_TEST_ESTATE_DIR"] else {
        fputs("mootx01-daemon-contract-host: MOOT_CONTRACT_TEST_ESTATE_DIR not set\n", stderr)
        return 1
    }
    let portStr = ProcessInfo.processInfo.environment["MOOT_CONTRACT_TEST_HTTP_PORT"] ?? "0"
    let requestedPort = UInt16(portStr) ?? 0

    let estateDir = URL(fileURLWithPath: estateDirPath)

    // ── Step 1: bind socket ────────────────────────────────────────────────────
    // Port 0 lets the OS assign a free port, preventing collisions when multiple
    // contract-test processes run in parallel: read-only tests share one daemon;
    // state-changing tests start their own.
    let preBinder = HTTPServer(
        dispatcher: ARIA_MCPDispatcher(
            info: ARIA_MCPDispatcher.ServerInfo(
                name: "mootx01-contract-host-pre-bind",
                version: "0.0.0"
            ),
            communityHandler: ContractHostNoOpHandler()
        ),
        port: requestedPort,
        firstPartyAuth: nil
    )
    let preBound: (fd: Int32, port: UInt16)
    do {
        preBound = try preBinder.bind()
    } catch {
        fputs("mootx01-daemon-contract-host: pre-bind failed: \(error)\n", stderr)
        return 1
    }

    let instanceID = UUID()
    let estateID = UUID()
    let actualEndpoint = "http://127.0.0.1:\(preBound.port)\(ServingProfile.mootx01.requestPath)"

    var descriptor = FirstPartyDescriptor(
        schemaVersion: FirstPartyAuthProtocol.descriptorSchemaVersion,
        providerIdentifier: ServingProfile.mootx01.providerIdentifier,
        serviceIdentifier: ServingProfile.mootx01.serviceIdentifier,
        endpoint: actualEndpoint,
        authProtocol: FirstPartyAuthProtocol.authProtocolIdentifier,
        authKeyIdentifier: ServingProfile.mootx01.authKeyIdentifier,
        publishedAt: UInt64(Date().timeIntervalSince1970),
        instanceIdentifier: instanceID,
        estateIdentifier: estateID,
        binaryVersion: "1.1.0",
        contractRevision: FirstPartyAuthProtocol.contractRevision,
        mcpProtocolVersion: FirstPartyAuthProtocol.mcpProtocolVersion,
        capabilities: [
            DescriptorPublisher.authenticatedFirstPartyCapability,
            "resident-estate",
            "tool-surface",
        ].sorted(),
        credentialGeneration: 1,
        descriptorGeneration: 0,
        descriptorMAC: []
    )
    let providerVector = ProviderVersionVector.current
    descriptor.descriptorMAC = ProviderVersionVector.schema3MAC(
        descriptor: descriptor,
        vector: providerVector,
        installationRoot: testRoot,
        profile: .mootx01
    )

    let descriptorData = DescriptorPublisher.encode(descriptor, vector: providerVector)
    let descriptorFile = estateDir.appendingPathComponent("daemon-descriptor.v2.json")
    do {
        // Atomic write: write to a temp file and rename so the harness never reads
        // a partial descriptor (the harness polls until the file is present).
        let tmp = descriptorFile.appendingPathExtension("tmp")
        try descriptorData.write(to: tmp, options: .atomic)
        try FileManager.default.moveItem(at: tmp, to: descriptorFile)
    } catch {
        fputs("mootx01-daemon-contract-host: failed to write descriptor: \(error)\n", stderr)
        return 1
    }

    // ── Step 3: build coordinators via the shared composition function ─────────
    // Uses CommunityResidentMain.makeCommunityDispatch — the SAME function the
    // production daemon calls — over a transient record (plaintext, identity in
    // memory) and slow poll intervals, so a terminated test host leaves no
    // Keychain residue.
    let ownerID = MootProductIdentity.Services.contractHostOwner
    // A transient catalog record over the scratch directory: plaintext, identity
    // in memory, never written to any catalog file, so the test host leaves no
    // Keychain residue and never touches the machine's estates.
    let contractRecord = EstateRecord(name: "contract", directory: estateDir.appendingPathComponent("contract", isDirectory: true), kind: .transient)
    // The estate host and the HTTP server share this kit (see estateKit below).
    let contractKit = GeniusLocusKit()
    let contractHost = CommunityEstateHost(record: contractRecord, kit: contractKit, ownerIdentifier: ownerID)
    let providerState = CommunityProviderState(
        instanceIdentifier: instanceID,
        estateIdentifier: estateID
    )
    let communityDispatch: CommunityContractDispatch
    do {
        communityDispatch = try await CommunityResidentMain.makeCommunityDispatch(
            host: contractHost,
            layoutURL: estateDir,
            state: providerState,
            // Slow poll intervals: background workers are irrelevant for contract tests,
            // which only exercise the sidecar and tool dispatch layer. Keeping intervals
            // high prevents spurious watcher events from racing with test assertions.
            obsidianWatcherPollSeconds: 600,
            obsidianEstatePollSeconds: 3600,
            obsidianHealthCheckSeconds: 600
        )
    } catch {
        fputs("mootx01-daemon-contract-host: coordinator init failed: \(error)\n", stderr)
        return 1
    }

    // ── Step 4: build auth server + HTTP server ────────────────────────────────
    // AriaMCP's DEBUG-only test-root entry supplies the test root without Keychain
    // access. credentialGeneration must equal the value embedded in the descriptor (1).
    // A release build never reaches here: ContractHostRoot refuses at start with
    // exit 1. The #else exists only so a release build compiles.
    #if DEBUG
    let authServer: FirstPartyAuthServer? = FirstPartyAuthServer(
        testRoot: testRoot,
        credentialGeneration: 1,
        descriptor: descriptor,
        serverName: "mootx01",
        now: { UInt64(Date().timeIntervalSince1970) },
        randomBytes: ProductionRandomness.secRandomBytes
    )
    #else
    let authServer: FirstPartyAuthServer? = nil
    #endif
    guard let authServer else {
        fputs("mootx01-daemon-contract-host: the test-root auth entry exists only in debug builds; this host cannot serve from a release build\n", stderr)
        return 1
    }
    let dispatcher = ARIA_MCPDispatcher(
        info: ARIA_MCPDispatcher.ServerInfo(name: "mootx01", version: "1.1.0"),
        communityHandler: communityDispatch
    )
    // The HTTP server comes from the shared resident factory, so the harness serves
    // the HTTP surface production serves. The roster is empty: the contract host is
    // not registered as a hosted estate, so the first-party hosted-estates method
    // answers its sealed "Hosted estates unavailable" error. The kit is still passed:
    // it is the kit the contract host runs on, and the method reads estates through
    // it when a roster exists.
    let server = CommunityResidentMain.makeResidentServer(
        dispatcher: dispatcher,
        port: requestedPort,
        firstPartyAuth: authServer,
        applicationService: nil,
        estateHosts: [],
        estateKit: contractKit
    )

    // ── Step 5: SIGTERM handler + serve ───────────────────────────────────────
    // serve(withFD:) exits cooperatively: on Task cancellation it sets the stop
    // flag and writes one byte to the accept thread's wake pipe; the accept thread
    // alone closes the listen fd, after its last accept, and serve returns only
    // once that thread has exited, so the process exits cleanly on SIGTERM.
    let shutdownTask = Task {
        await server.serve(withFD: preBound.fd)
    }
    signal(SIGTERM, SIG_IGN)
    let sigSource = DispatchSource.makeSignalSource(signal: SIGTERM, queue: .main)
    sigSource.setEventHandler { shutdownTask.cancel() }
    sigSource.resume()

    await shutdownTask.value

    return 0
}
