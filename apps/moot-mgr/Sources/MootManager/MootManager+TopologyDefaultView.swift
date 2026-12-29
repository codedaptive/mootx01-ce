// MootManager+TopologyDefaultView.swift: setting the topology default view.

extension MootManager {
    /// Set the topology view the dashboard opens by default (the gated
    /// `topology/default-view` verb), in memory and in the prefs sidecar.
    /// A sidecar write failure is logged, not thrown, as for retention.
    ///
    /// - Parameter id: A view id from `TopologyDefaultView.views`.
    /// - Throws: `ManagerError.unknownTopologyView` for any other id; nothing is stored.
    public func setTopologyDefaultView(_ id: String) throws {
        guard TopologyDefaultView.isKnown(id) else { throw ManagerError.unknownTopologyView }
        topologyDefaultView = id
        persistPrefs { $0.topologyDefaultView = id }
    }
}
