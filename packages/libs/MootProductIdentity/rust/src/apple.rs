// apple.rs — identifiers Apple ties to the signing identity.

pub const APP_GROUP: &str = "group.com.codedaptive.mootx01";
pub const SPOTLIGHT_DOMAIN: &str = "com.codedaptive.mootx01.memory";
pub const MINING_REFRESH_TASK_IDENTIFIER: &str = "com.codedaptive.mootx01.mining.refresh";
pub const SHARE_ERROR_DOMAIN: &str = "com.codedaptive.mootx01.share";

pub mod bundle_identifiers {
    pub const MACOS_APP: &str = "com.codedaptive.mootx01.macos";
    pub const IOS_APP: &str = "com.codedaptive.mootx01.ios";
    pub const COMMUNITY_MACOS_APP: &str = "com.codedaptive.mootx01.community.macos";
    pub const DAEMON_PROVIDER: &str = "com.codedaptive.mootx01.macos.daemonprovider";
    pub const DAEMON_HELPER: &str = "com.codedaptive.mootx01.macos.daemonhelper";
    pub const DAEMON_PROOF_HOST: &str = "com.codedaptive.mootx01.macos.daemonproofhost";
    pub const CUSTODY_PROOF_SANDBOX_HELPER: &str =
        "com.codedaptive.mootx01.macos.custodyproof.sandboxhelper";
    pub const CUSTODY_PROOF_DEVELOPER_ID_DAEMON: &str =
        "com.codedaptive.mootx01.macos.custodyproof.developeriddaemon";
}
