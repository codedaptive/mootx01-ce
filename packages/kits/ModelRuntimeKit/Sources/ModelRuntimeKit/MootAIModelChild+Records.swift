#if os(macOS)
import Foundation

/// What the actor records about a request on the pipe and about a child still
/// unreaped past its reap deadline.
extension MootAIModelChild {
    /// A killed child that was still unreaped when its reap deadline passed.
    struct PendingReap {
        /// The launch serial of the child, so only its own reap clears the entry.
        let serial: UInt64
        let processID: pid_t
        /// The reap deadline it outlived, in seconds: what a refused start reports.
        let waitedSeconds: TimeInterval
        /// The killed child, so a start can see its exit without waiting on the background reap.
        let stopped: MootAIProcess
    }

    struct InFlight {
        var continuation: CheckedContinuation<Outcome, Never>?
        let packageID: String?
        let unit: ModelComputeUnit?
        let answersWork: Bool
        let child: UInt64
        let withModel: Bool
        var watchdog: Task<Void, Never>?
        var watchdogSeconds: TimeInterval?
    }

    enum Outcome {
        case answered(MootAIProtocol.Response)
        case died(String, movedDown: Bool?)
        case protocolFault(String)
        case timedOut
        case cancelled
    }
}
#endif
