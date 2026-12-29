#if os(macOS)
import Foundation
import Synchronization

actor MootAIModelChild {
    private let queue = DispatchSerialQueue(label: MootAIChild.subsystem + ".MootAIModelChild")

    nonisolated var unownedExecutor: UnownedSerialExecutor { queue.asUnownedSerialExecutor() }

    let model: String
    let requestedUnit: ModelComputeUnit?
    let executableURL: URL
    let argumentsPrefix: [String]
    let limits: MootAIChildLimits
    let uptime: @Sendable () -> TimeInterval
    let onChildDeath: (@Sendable (ModelPackageDescriptor) -> Void)?
    let requestIDs: MootAIRequestIDs
    nonisolated let memory = MootAIMemoryProbe()
    nonisolated let classificationArrivals = Mutex<UInt64>(0)

    var hosting = MootAIHosting()
    var gpuFirst: Set<String> = []
    var startUnit: ModelComputeUnit?
    var child: MootAIProcess?
    var launches: UInt64 = 0
    var inFlight: [UInt64: InFlight] = [:]
    var free: [ModelComputeUnit: Int] = [:]
    var states: [String: ModelLoadStatus] = [:]
    var restartDue = false
    var packages: [String: MootAIProtocol.ClassifierLoad] = [:]
    var childPackages: Set<String> = []
    var loadingPackages: Set<String> = []
    var gracefulExitSeconds = MootAIProcess.gracefulExitSeconds
    var reapObservation: @Sendable (Process) -> Bool = { $0.isRunning }
    var pendingReap: PendingReap?
    var candidateProcessID: @Sendable (pid_t) -> pid_t = { $0 }
    var deathsInARow = 0
    var lastDeath: TimeInterval?
    var waiters: [CheckedContinuation<Void, Never>] = []
    var waitingForSlot = 0
    var useGeneration: UInt64 = 0

    init(model: String, requestedUnit: ModelComputeUnit?, executableURL: URL, argumentsPrefix: [String],
         limits: MootAIChildLimits, uptime: @escaping @Sendable () -> TimeInterval,
         onChildDeath: (@Sendable (ModelPackageDescriptor) -> Void)?, requestIDs: MootAIRequestIDs) {
        self.model = model
        self.requestedUnit = requestedUnit
        self.startUnit = requestedUnit
        self.executableURL = executableURL
        self.argumentsPrefix = argumentsPrefix
        self.limits = limits
        self.uptime = uptime
        self.onChildDeath = onChildDeath
        self.requestIDs = requestIDs
    }
}
#endif
