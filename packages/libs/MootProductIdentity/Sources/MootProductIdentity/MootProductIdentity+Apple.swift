// MootProductIdentity+Apple.swift — the identifiers Apple registers for the signed products.

extension MootProductIdentity {

    // MARK: Apple

    /// Identifiers Apple registers for the signed products. Mirrors of
    /// `project.yml` and the entitlements, pinned by the fixture.
    public enum Apple {
        /// The app group every process family shares (`group.<vendorRoot>`).
        public static let appGroup = "group.\(vendorRoot)"
        /// Spotlight domain for indexed memories.
        public static let spotlightDomain = vendor("memory")
        /// BGTaskScheduler identifier of the mining refresh.
        public static let miningRefreshTaskIdentifier = vendor("mining.refresh")
        /// NSError domain of the share extension.
        public static let shareErrorDomain = vendor("share")

        public enum BundleIdentifiers {
            public static let macOSApp = vendor("macos")
            public static let iOSApp = vendor("ios")
            public static let communityMacOSApp = vendor("community.macos")
            public static let daemonProvider = vendor("macos.daemonprovider")
            public static let daemonHelper = vendor("macos.daemonhelper")
            public static let daemonProofHost = vendor("macos.daemonproofhost")
            public static let custodyProofSandboxHelper = vendor("macos.custodyproof.sandboxhelper")
            public static let custodyProofDeveloperIDDaemon = vendor("macos.custodyproof.developeriddaemon")
        }
    }
}
