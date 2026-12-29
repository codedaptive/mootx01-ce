// FaultTarget.swift
//
// The CloudZoneFake operations a FaultInjector can queue faults for.

/// An operation whose next eligible call consumes one queued fault.
public enum FaultTarget: Hashable, Sendable {
    /// A record-save batch containing application data, excluding slot-only saves.
    case modifyRecords
    /// A fetch by record ID, including slot-registry fetches.
    case fetch
    /// A zone-change fetch used by the engine's pull cycle.
    case fetchZoneChanges
    /// A zone modification used while enabling an engine.
    case modifyRecordZones
}
