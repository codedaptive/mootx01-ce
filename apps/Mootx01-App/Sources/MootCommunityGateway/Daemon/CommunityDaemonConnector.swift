// macOS-only: the connector holds closures; production constructors bind them to
// DaemonReadiness and, when required, CommunityContractIdentity.verify. The internal
// readiness initializer is how the live and first-party factories choose whether to
// verify the Community contract; the internal closure initializer is the test seam. iOS is embedded-only and every live factory there
// returns UnavailableCommunityDaemonConnector.
#if os(macOS)
/// Maps readiness outcomes and releases a ready caller after any configured
/// contract verification succeeds.
public actor CommunityDaemonConnector: CommunityDaemonConnecting {
    private let connectReadiness: @Sendable () async -> DaemonReadinessState
    private let readyCaller: @Sendable () async -> (any MootEstateCalling)?
    private let verifyContract: (@Sendable (any MootEstateCalling, DaemonDescriptor) async -> CommunityContractIdentity.Verdict)?

    public init(readiness: DaemonReadiness) {
        self.init(readiness: readiness, verifiesCommunityContract: true)
    }

    init(readiness: DaemonReadiness, verifiesCommunityContract: Bool) {
        let verifyContract: (@Sendable (any MootEstateCalling, DaemonDescriptor) async -> CommunityContractIdentity.Verdict)?
        if verifiesCommunityContract {
            verifyContract = { await CommunityContractIdentity.verify(caller: $0, descriptor: $1) }
        } else {
            verifyContract = nil
        }
        self.init(
            connectReadiness: { await readiness.connect() },
            // Preserve the authenticated MootCaller: sync requests require its exchange transport.
            readyCaller: { await readiness.callerIfReady() },
            verifyContract: verifyContract
        )
    }

    init(
        connectReadiness: @escaping @Sendable () async -> DaemonReadinessState,
        readyCaller: @escaping @Sendable () async -> (any MootEstateCalling)?,
        verifyContract: (@Sendable (any MootEstateCalling, DaemonDescriptor) async -> CommunityContractIdentity.Verdict)?
    ) {
        self.connectReadiness = connectReadiness
        self.readyCaller = readyCaller
        self.verifyContract = verifyContract
    }

    public func connect() async -> CommunityDaemonConnection {
        switch await connectReadiness() {
        case .unavailable:
            return CommunityDaemonConnection(state: .unavailable)
        case .superseded:
            return CommunityDaemonConnection(state: .starting)
        case .incompatible:
            return CommunityDaemonConnection(state: .incompatible)
        case .authenticationFailed:
            return CommunityDaemonConnection(state: .authenticationFailed)
        case .handshakeFailed:
            return CommunityDaemonConnection(state: .handshakeFailed)
        case .updateDaemonRequired(let found, let minimum):
            return CommunityDaemonConnection(
                state: .updateDaemonRequired(found: found, minimum: minimum)
            )
        case .updateAppRequired(let found, let maximumExclusive):
            return CommunityDaemonConnection(
                state: .updateAppRequired(found: found, maximumExclusive: maximumExclusive)
            )
        case .ready(let descriptor):
            guard let caller = await readyCaller() else {
                return CommunityDaemonConnection(state: .handshakeFailed)
            }
            if let verifyContract {
                switch await verifyContract(caller, descriptor) {
                case .accepted:
                    break
                case .incompatible:
                    return CommunityDaemonConnection(state: .incompatible)
                case .failed:
                    return CommunityDaemonConnection(state: .handshakeFailed)
                }
            }
            let identity = EstateIdentity.daemon(
                estate: descriptor.estateIdentifier,
                service: descriptor.serviceIdentifier
            )
            return CommunityDaemonConnection(state: .ready(identity), caller: caller)
        }
    }
}
#endif // os(macOS)
