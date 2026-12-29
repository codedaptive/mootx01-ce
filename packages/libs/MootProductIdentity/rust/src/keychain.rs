// keychain.rs — Keychain service and access-group names.

pub const ESTATE_KEY_SERVICE: &str = "com.codedaptive.mootx01";
pub const SHARED_ACCESS_GROUP: &str = "com.codedaptive.mootx01.shared";
pub const ESTATE_IDENTITY_SERVICE: &str = "com.mootx01.estate.identity";
pub const LAN_CREDENTIAL_SERVICE: &str = "com.codedaptive.mootx01.lan-credential";
pub const DAEMON_AUTH_SERVICE: &str = "com.codedaptive.mootx01.daemon-auth";
pub const DAEMON_PROOF_SERVICE: &str = "com.codedaptive.mootx01.daemon-proof";
pub const CROSS_INSTALL_CUSTODY_PROOF_SERVICE: &str =
    "com.codedaptive.mootx01.cross-install-custody-proof";
pub const SECRET_SYNC_SIGNING_HANDLE_SERVICE: &str =
    "com.codedaptive.mootx01.secret-sync.signing-handle";
pub const SECRET_SYNC_AGREEMENT_HANDLE_SERVICE: &str =
    "com.codedaptive.mootx01.secret-sync.agreement-handle";
pub const SECRET_SYNC_PROTECTED_HEAD_SERVICE: &str =
    "com.codedaptive.mootx01.secret-sync.protected-head";
pub const SYNC_TIER_SERVICE_PREFIX: &str = "com.codedaptive.mootx01.sync-tier.";
pub const SYNC_TIER_ACCESS_GROUP: &str = "com.codedaptive.mootx01";
pub const ESTATE_SURGERY_CLONE_RECIPIENT_SERVICE: &str =
    "com.codedaptive.mootx01.estate-surgery.clone-recipient";

mod sync_tier_service;

pub use sync_tier_service::sync_tier_service;
