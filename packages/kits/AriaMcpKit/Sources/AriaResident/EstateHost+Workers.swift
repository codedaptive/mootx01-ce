// EstateHost+Workers.swift
import Foundation
import AriaMCP
import CognitionKit
import FactExtractionKit
import GeniusLocusKit
import LatticeLib
import NeuronKit
import ObserverSink
import Synchronization

extension EstateHost {
    /// Starts one worker loop. The ledger is raised before the Task exists and
    /// lowered as the loop's last act.
    func launchWorker(_ loop: @escaping @Sendable (EstateHostStopSignal) async -> Void) {
        let stop = stopSignal
        let ledger = self.ledger
        ledger.began()
        workerTasks.append(Task {
            await loop(stop)
            ledger.ended()
        })
    }

    // MARK: worker loops

    static func runDutyWorker(
        stop: EstateHostStopSignal,
        kind: DutyKind,
        period: Duration,
        enqueues: Bool,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        secret: String?
    ) async {
        var lastRemaining: Int? = nil
        while !Task.isCancelled && !stop.isStopped {
            let now = Date()
            do {
                let report: DutyDrainReport?
                if kind == .factExtraction {
                    report = try await AriaResident.runFactExtractionDutyCycle(
                        kit: kit, handle: handle, now: now)
                } else {
                    if enqueues { _ = try await kit.enqueueDuty(kind, in: handle, now: now) }
                    report = try await kit.drainDuty(kind, in: handle, now: now)
                }
                if let report {
                    if dutyDrainLineDue(lastRemaining: lastRemaining, report: report) {
                        await logDutyReport(report, kit: kit, handle: handle, now: now)
                    }
                    lastRemaining = report.remainingDebt
                }
            } catch GeniusLocusKitError.estateNotOpen {
                return
            } catch {
                Logging.stderr.log(AriaResident.dutyFailureLine(kind, error: "\(error)", secret: secret))
            }
            await stop.sleep(for: period)
        }
    }

    private static func logDutyReport(
        _ report: DutyDrainReport, kit: GeniusLocusKit, handle: EstateHandle, now: Date
    ) async {
        let status = try? await kit.dutyDebtStatus(report.kind, in: handle, now: now)
        Logging.stderr.log(dutyReportLine(report) + (status.map(dutyDebtSuffix) ?? ""))
    }
}
