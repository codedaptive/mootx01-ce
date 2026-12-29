import Foundation
import AriaMCP
import CognitionKit
import FactExtractionKit
import GeniusLocusKit
import LatticeLib
import NeuronKit
import ObserverSink
import PersistenceKit
import Synchronization

extension EstateHost {
    // MARK: stop

    /// Stops the host and reports what it did. Idempotent: the first call does
    /// the work, a concurrent or later call awaits it and returns the same report.
    ///
    /// Order:
    /// 1. latch the worker stop signal and request the governor stop together;
    /// 2. join every worker and the governor (a claim in flight finishes first);
    /// 3. for a `.host` host, close the estate;
    /// 4. join the stragglers that only resolve after the close, when this stop
    ///    ended the estate;
    /// 5. for a `.host` host, remove the marker, but only when the close
    ///    succeeded or the estate was already not open.
    func stop() async -> EstateHostStopReport {
        if let stopTask {
            return await stopTask.value
        }
        // No await between the check above and this store, so an actor-reentrant
        // second caller always finds the Task.
        let task = Task { await self.performStop() }
        stopTask = task
        return await task.value
    }

    private func performStop() async -> EstateHostStopReport {
        // A start in flight finishes first, so stop never races a half-wired host.
        if let startTask { _ = try? await startTask.value }
        phase = .stopped

        // 1. Latch both stops at the same moment. Neither interrupts a claim.
        stopSignal.stop()
        governor?.requestStop()

        // 2. Join the workers, then the governor and its run loop.
        let joined = workerTasks.count
        for task in workerTasks { await task.value }
        if let governor { await governor.stop() }
        await governorRunTask?.value
        let liveAtClose = ledger.liveCount

        // 3. Close the estate, when this host owns it. Only after every worker
        // has ended, so no claim can run against a closed estate.
        var closed = false
        var closeError: String?
        var notOpenAnymore = false
        if config.ownership == .host {
            do {
                try await kit.close(handle)
                closed = true
            } catch GeniusLocusKitError.estateNotOpen {
                notOpenAnymore = true
            } catch {
                let redacted = redactPostgresSecrets("\(error)", connectionString: config.connectionSecret)
                closeError = redacted
                Logging.stderr.log("AriaResident estate host: close failed for \(handle.estateUUID.uuidString): \(redacted)")
            }
        }

        // 4. The accelerator rebuild waits on a matrix refresh that the close
        // cancels, so it is joined only when this stop ended the estate. A failed
        // close cancels nothing, and a join would wait out the whole rebuild; the
        // task then finishes on its own, as a caller-owned estate's does.
        if closed || notOpenAnymore {
            await acceleratorTask?.value
        }

        // 5. The marker names a served estate; remove it only when the estate is
        // really closed, so a failed close leaves the marker that still tells the
        // truth.
        if wroteMarker, let marker = config.marker, closed || notOpenAnymore {
            do {
                try FileManager.default.removeItem(at: marker.url)
            } catch {
                Logging.stderr.log("AriaResident estate host: marker removal failed at \(marker.url.path): \(error)")
            }
        }

        Logging.stderr.log(
            "AriaResident estate host stopped (estate: \(handle.estateUUID.uuidString), workers joined: \(joined), closed: \(closed))")
        return EstateHostStopReport(
            workersJoined: joined, liveWorkersAtClose: liveAtClose,
            closed: closed, closeError: closeError)
    }
}
