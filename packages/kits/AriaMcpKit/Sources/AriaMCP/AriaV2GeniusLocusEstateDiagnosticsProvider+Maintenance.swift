import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2GeniusLocusEstateDiagnosticsProvider {
    public func drains(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2DrainStatusData {
        try validate(context)
        return AriaV2DrainStatusData(drains: try await typedDrains(now: context.now()))
    }

    public func rebuild(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2RebuildStatusData {
        try validate(context)
        let matrix = try await kit.matrixRefreshStatus(handle)
        let active = await kit.derivedRebuildActive(for: handle)
        let stored = try? await kit.meta(in: handle, key: AriaV2MaintenanceReceipt.metaKey)
        let last = stored.flatMap { $0.data(using: .utf8) }.flatMap { try? JSONValue.parse($0) }
        let progress = await kit.derivedRebuildProgress(for: handle)
        return AriaV2RebuildStatusData(
            state: active || matrix.phase == .running || matrix.phase == .queued ? "running" : "idle",
            matrix: matrix, lastMaintenance: last, progress: progress)
    }

    public func timing(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2TimingReportData {
        try validate(context)
        let (events, truncated) = try await timingEvents()
        let derivation = deriveTimings(events: events, sinceExclusiveMs: 0)
        return AriaV2TimingReportData(
            sinceMilliseconds: 0,
            watermarkMilliseconds: derivation.watermarkMs,
            truncated: truncated)
    }

    private func timingEvents() async throws -> ([TimingAuditEvent], Bool) {
        var events: [TimingAuditEvent] = []
        var cursor: HLC?
        var truncated = false
        let pageSize = 4_096
        while events.count < Self.timingWindowMaxEvents {
            let page = try await kit.auditEvents(handle, after: cursor, limit: pageSize)
            let remaining = Self.timingWindowMaxEvents - events.count
            events.append(contentsOf: page.prefix(remaining).map {
                TimingAuditEvent(
                    verb: $0.verb,
                    physicalTimeMs: $0.hlc.physicalTime,
                    rowID: $0.rowId,
                    reason: $0.reason)
            })
            if page.count > remaining {
                truncated = true
                break
            }
            guard page.count == pageSize, let last = page.last else { break }
            cursor = last.hlc
        }
        if events.count == Self.timingWindowMaxEvents { truncated = true }
        return (events, truncated)
    }

    /// The estate's drain statuses, read at the caller's instant `now`.
    func typedDrains(now: Date) async throws -> [AriaV2DrainStatusEntry] {
        let statuses = try await kit.drainStatuses(handle, now: now)
        return statuses.map {
            AriaV2DrainStatusEntry(
                name: $0.name,
                state: $0.isDraining ? "draining" : "idle",
                pending: $0.pending,
                detail: $0.detail,
                rejected: $0.rejected)
        }
    }
}
