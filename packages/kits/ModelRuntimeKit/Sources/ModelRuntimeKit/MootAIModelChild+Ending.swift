#if os(macOS)
import Foundation
import os

extension MootAIModelChild {
    func childEnded(serial: UInt64, reason: String, pipeEnded: Bool, protocolFault: Bool = false) {
        guard serial == launches, let child else { return }
        let process = child.process
        let endedByItself = pipeEnded && Self.hasEnded(process, within: 1)
        let reaped = child.stop(graceful: false)
        let crashed: Bool
        if reaped {
            let how = process.terminationReason == .uncaughtSignal ? "signal" : "exit status"
            MootAIChild.log.error("mootai child \(process.processIdentifier, privacy: .public) ended (\(how, privacy: .public) \(process.terminationStatus, privacy: .public)): \(reason, privacy: .public)")
            memory.detach()
            crashed = endedByItself && process.terminationReason == .uncaughtSignal
                && Self.crashSignals.contains(process.terminationStatus)
        } else {
            MootAIChild.log.error("mootai child \(process.processIdentifier, privacy: .public) ended (not yet reaped \(child.reapDeadlineSeconds, privacy: .public) s after its kill): \(reason, privacy: .public)")
            crashed = false
            recordPendingReap(child, serial: serial)
        }
        let ended = inFlight
        let movedDown: Bool? = pipeEnded ? ended.values.contains(where: \.withModel) && moveDown() : nil
        self.child = nil
        childPackages = []
        deathsInARow += 1
        lastDeath = uptime()
        inFlight = [:]
        if crashed { reportCrash(of: ended.values) }
        for entry in ended.values {
            entry.watchdog?.cancel()
            entry.continuation?.resume(returning: protocolFault ? .protocolFault(reason) : .died(reason, movedDown: movedDown))
        }
        wake()
    }

    func reportCrash(of ended: Dictionary<UInt64, InFlight>.Values) {
        for packageID in Set(ended.compactMap(\.packageID)).sorted() {
            if let descriptor = packages[packageID]?.descriptor { onChildDeath?(descriptor) }
        }
    }

    func moveDown() -> Bool {
        let known = unit(of: model)
        guard let next = MootAIMoveDown.next(diedOn: known, startUnit: startUnit, gpuFirst: !gpuFirst.isEmpty) else {
            return false
        }
        let diedOn = MootAIMoveDown.unit(diedOn: known, startUnit: startUnit, gpuFirst: !gpuFirst.isEmpty)
        startUnit = next
        MootAIChild.log.notice("mootai: \(self.model, privacy: .public)'s child died on \(diedOn.rawValue, privacy: .public); restarting it at \(next.rawValue, privacy: .public) (--start-unit)")
        return true
    }

    static func hasEnded(_ process: Process, within seconds: TimeInterval) -> Bool {
        let deadline = ContinuousClock.now.advanced(by: .milliseconds(Int(seconds * 1000)))
        while process.isRunning, ContinuousClock.now < deadline { usleep(10_000) }
        return !process.isRunning
    }
}
#endif
