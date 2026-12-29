// MootProductIdentity+Services.swift — the names the product registers with the operating system.

extension MootProductIdentity {

    // MARK: Services

    /// Names the product registers with the operating system for its own
    /// processes and network presence.
    public enum Services {
        /// launchd label of the resident mootx01 daemon (`com.mootx01.daemon`).
        public static let daemonLabel = product("daemon")
        /// launchd label of the moot-mgr resident host (`com.mootx01.mgr`).
        public static let managerLabel = product("mgr")
        /// Owner identifier the daemon contract host files under.
        public static let contractHostOwner = product("daemon.contracthost")
        /// launchd label of the bundle-form daemon provider registration,
        /// under the vendor root because it is the signed bundle's agent.
        public static let daemonProviderLaunchAgentLabel = vendor("daemon")
        /// Bonjour service type the resident advertises (`project.yml`
        /// `NSBonjourServices`).
        public static let bonjourServiceType = "_mootx01._tcp"
        /// Bonjour service type of the federation relay.
        public static let federationBonjourServiceType = "_mootx01-fed._tcp"
        /// URL scheme the app registers (`project.yml` `CFBundleURLSchemes`).
        public static let urlScheme = "mootx01"
    }
}
