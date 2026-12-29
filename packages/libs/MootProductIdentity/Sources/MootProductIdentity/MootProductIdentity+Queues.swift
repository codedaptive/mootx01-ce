// MootProductIdentity+Queues.swift — the thread and dispatch queue labels.

extension MootProductIdentity {

    // MARK: Queues

    /// Thread and dispatch queue labels, all under the product root. Visible
    /// only in a debugger or a crash report.
    public enum Queues {
        public static let ariaHTTPAccept = product("ariamcp.http.accept")
        /// Stable name for the raw-read thread in the HTTP transport. Used by the
        /// test gate to assert the read is NOT running on the shared pool.
        public static let ariaHTTPRawRead = product("ariamcp.rawread")
        public static let managerControlChannelAccept = product("mgr.controlchannel.accept")
        public static let managerHTTPReadAPIAccept = product("mgr.httpreadapi.accept")
        public static let lanDiscovery = product("landiscovery")
        public static let lanBrowser = product("lanbrowser")
    }
}
