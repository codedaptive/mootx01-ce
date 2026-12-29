import Foundation
import GeniusLocusKit

extension ToolDispatcher {
    /// Return a dispatcher that also addresses `additional`, with the
    /// same default estate. Value-semantic (returns a new dispatcher)
    /// because `ToolDispatcher` is an immutable `Sendable` struct; the
    /// kit reference and default `handle` are carried over unchanged.
    /// Re-registering an estate already present replaces its entry,
    /// which is harmless because handles are keyed by a stable UUID.
    /// The existing `jobRegistry` is forwarded so polling still works
    /// on dispatchers produced by `registering(_:)`.
    public func registering(_ additional: EstateHandle) -> ToolDispatcher {
        var next = estates
        next[additional.estateUUID] = additional
        return ToolDispatcher(kit: kit, handle: handle, estates: next,
                              jobRegistry: jobRegistry, recallLedger: recallLedger,
                              sensitivityUnlockLedger: sensitivityUnlockLedger,
                              monitoringControl: monitoringControl,
                              buildSerial: buildSerial, serverIdentity: serverIdentity,
                              versionSkewAdvisory: versionSkewAdvisory,
                              updateAdvisoryProvider: updateAdvisoryProvider,
                              environment: environment,
                              benchClock: benchClock,
                              modeSessionState: modeSessionState,
                              v2MemoryListCursorSession: v2MemoryListCursorSession,
                              contradictionReferences: contradictionReferences,
                              posture: posture,
                              referenceExpansionLimits: referenceExpansionLimits)
    }

    /// Every estate this dispatcher addresses: the default estate and each
    /// estate added by `registering(_:)`. The order is unspecified, because
    /// `estates` is a dictionary; a caller that needs an order sorts. The admin
    /// listing reads this to decide which estates to report.
    public var registeredEstates: [EstateHandle] {
        Array(estates.values)
    }

    /// Return a copy of this dispatcher with `control` wired as the monitoring
    /// seam. Used by `AriaResident.runResidentDaemon` to inject the stats-store
    /// control AFTER the stats store is opened (the store is opened inside
    /// `runResidentDaemon`, after the dispatcher is first constructed). All
    /// other state — kit, handle, ledgers, estate map — is forwarded unchanged.
    public func withMonitoringControl(_ control: (any MonitoringControl)?) -> ToolDispatcher {
        ToolDispatcher(kit: kit, handle: handle, estates: estates,
                       jobRegistry: jobRegistry, recallLedger: recallLedger,
                       sensitivityUnlockLedger: sensitivityUnlockLedger,
                       monitoringControl: control,
                       buildSerial: buildSerial, serverIdentity: serverIdentity,
                       versionSkewAdvisory: versionSkewAdvisory,
                       updateAdvisoryProvider: updateAdvisoryProvider,
                       environment: environment,
                       benchClock: benchClock,
                       modeSessionState: modeSessionState,
                       v2MemoryListCursorSession: v2MemoryListCursorSession,
                       contradictionReferences: contradictionReferences,
                       posture: posture,
                       referenceExpansionLimits: referenceExpansionLimits)
    }
}
