// fixture_parity_table.rs — the hand-maintained parity table: each constant the
// crate declares, keyed by its path in `Fixtures/product_identity.json`. Shared by
// the unit program (fixture_parity.rs) and the integration program
// (integration/fixture_parity_list.rs). Add each new constant here.

use moot_product_identity::*;
use std::collections::BTreeMap;

/// One listed constant: its source name and its value.
pub(crate) struct Listed {
    pub(crate) name: &'static str,
    pub(crate) value: &'static str,
}

macro_rules! c {
    ($path:expr, $konst:path) => {
        ($path, Listed { name: stringify!($konst), value: $konst })
    };
}

pub(crate) fn listed() -> BTreeMap<&'static str, Listed> {
    use apple::bundle_identifiers as b;
    BTreeMap::from([
        c!("productRoot", PRODUCT_ROOT),
        c!("vendorRoot", VENDOR_ROOT),
        c!("storage.applicationSupportFolder", storage::APPLICATION_SUPPORT_FOLDER),
        c!("storage.unixDataFolder", storage::UNIX_DATA_FOLDER),
        c!("storage.latticeFolder", storage::LATTICE_FOLDER),
        c!("storage.catalogFile", storage::CATALOG_FILE),
        c!("storage.databasesFolder", storage::DATABASES_FOLDER),
        c!("storage.defaultEstateName", storage::DEFAULT_ESTATE_NAME),
        c!("storage.estateDatabaseFile", storage::ESTATE_DATABASE_FILE),
        c!("storage.communityDaemonFolder", storage::COMMUNITY_DAEMON_FOLDER),
        c!("storage.identityFolder", storage::IDENTITY_FOLDER),
        c!("logging.subsystem", logging::SUBSYSTEM),
        c!("services.daemonLabel", services::DAEMON_LABEL),
        c!("services.managerLabel", services::MANAGER_LABEL),
        c!("services.contractHostOwner", services::CONTRACT_HOST_OWNER),
        c!("services.daemonProviderLaunchAgentLabel", services::DAEMON_PROVIDER_LAUNCH_AGENT_LABEL),
        c!("services.bonjourServiceType", services::BONJOUR_SERVICE_TYPE),
        c!("services.federationBonjourServiceType", services::FEDERATION_BONJOUR_SERVICE_TYPE),
        c!("services.urlScheme", services::URL_SCHEME),
        c!("keychain.estateKeyService", keychain::ESTATE_KEY_SERVICE),
        c!("keychain.sharedAccessGroup", keychain::SHARED_ACCESS_GROUP),
        c!("keychain.estateIdentityService", keychain::ESTATE_IDENTITY_SERVICE),
        c!("keychain.lanCredentialService", keychain::LAN_CREDENTIAL_SERVICE),
        c!("keychain.daemonAuthService", keychain::DAEMON_AUTH_SERVICE),
        c!("keychain.daemonProofService", keychain::DAEMON_PROOF_SERVICE),
        c!("keychain.crossInstallCustodyProofService", keychain::CROSS_INSTALL_CUSTODY_PROOF_SERVICE),
        c!("keychain.secretSyncSigningHandleService", keychain::SECRET_SYNC_SIGNING_HANDLE_SERVICE),
        c!("keychain.secretSyncAgreementHandleService", keychain::SECRET_SYNC_AGREEMENT_HANDLE_SERVICE),
        c!("keychain.secretSyncProtectedHeadService", keychain::SECRET_SYNC_PROTECTED_HEAD_SERVICE),
        c!("keychain.syncTierServicePrefix", keychain::SYNC_TIER_SERVICE_PREFIX),
        c!("keychain.syncTierAccessGroup", keychain::SYNC_TIER_ACCESS_GROUP),
        c!("keychain.estateSurgeryCloneRecipientService", keychain::ESTATE_SURGERY_CLONE_RECIPIENT_SERVICE),
        c!("apple.appGroup", apple::APP_GROUP),
        c!("apple.spotlightDomain", apple::SPOTLIGHT_DOMAIN),
        c!("apple.miningRefreshTaskIdentifier", apple::MINING_REFRESH_TASK_IDENTIFIER),
        c!("apple.shareErrorDomain", apple::SHARE_ERROR_DOMAIN),
        c!("apple.bundleIdentifiers.macOSApp", b::MACOS_APP),
        c!("apple.bundleIdentifiers.iOSApp", b::IOS_APP),
        c!("apple.bundleIdentifiers.communityMacOSApp", b::COMMUNITY_MACOS_APP),
        c!("apple.bundleIdentifiers.daemonProvider", b::DAEMON_PROVIDER),
        c!("apple.bundleIdentifiers.daemonHelper", b::DAEMON_HELPER),
        c!("apple.bundleIdentifiers.daemonProofHost", b::DAEMON_PROOF_HOST),
        c!("apple.bundleIdentifiers.custodyProofSandboxHelper", b::CUSTODY_PROOF_SANDBOX_HELPER),
        c!("apple.bundleIdentifiers.custodyProofDeveloperIDDaemon", b::CUSTODY_PROOF_DEVELOPER_ID_DAEMON),
        c!("preferences.residency", preferences::RESIDENCY),
        c!("preferences.gatewayHasCompletedOnboarding", preferences::GATEWAY_HAS_COMPLETED_ONBOARDING),
        c!("preferences.gatewayIsAdvancedMode", preferences::GATEWAY_IS_ADVANCED_MODE),
        c!("preferences.gatewayShowQuickCapture", preferences::GATEWAY_SHOW_QUICK_CAPTURE),
        c!("preferences.portableOnPowerOnly", preferences::PORTABLE_ON_POWER_ONLY),
        c!("preferences.portableServiceName", preferences::PORTABLE_SERVICE_NAME),
        c!("queues.ariaHTTPAccept", queues::ARIA_HTTP_ACCEPT),
        c!("queues.ariaHTTPRawRead", queues::ARIA_HTTP_RAW_READ),
        c!("queues.managerControlChannelAccept", queues::MANAGER_CONTROL_CHANNEL_ACCEPT),
        c!("queues.managerHTTPReadAPIAccept", queues::MANAGER_HTTP_READ_API_ACCEPT),
        c!("queues.lanDiscovery", queues::LAN_DISCOVERY),
        c!("queues.lanBrowser", queues::LAN_BROWSER),
        c!("settings.defaultModelsReleaseCatalogURL", settings::DEFAULT_MODELS_RELEASE_CATALOG),
    ])
}

/// The listed constants' names: the last `::` segment of each listed constant's
/// path (the `stringify!` of `$konst`).
pub(crate) fn listed_names() -> std::collections::BTreeSet<&'static str> {
    listed().into_values().filter_map(|entry| entry.name.rsplit("::").next()).map(str::trim).collect()
}
