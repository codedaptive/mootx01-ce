use aria_mcp::estate_registry::{EstateOpening, EstateRegistry, OpenEstate};
use aria_mcp::server::{RuntimeEstate, ServerConfig};
use genius_locus_kit::EstateRecord;
use genius_locus_kit_migrations::MigrationChainError;
use persistence_kit::EstateEncryptionConfig;

use super::backup_for::backup_for;
use super::backup_for_path::backup_for_path;
use super::mount_request_backed::mount_request_backed;
use super::support::OWNER;

pub(super) fn refusal(path: &str, error: MigrationChainError) -> String {
    format!("aria-mcp: cannot open SQLite estate at {path:?}: {error}")
}

/// The request that mounts `record` as a SQLite estate under the transient
/// opening with `encryption_config`, whose mode gives the requested at-rest posture.
pub(super) fn mount_request_with(record: &EstateRecord, encryption_config: EstateEncryptionConfig) -> RuntimeEstate {
    mount_request_backed(record, encryption_config, backup_for(record))
}

/// The request that mounts `record` as a plaintext SQLite estate.
pub(super) fn mount_request(record: &EstateRecord) -> RuntimeEstate {
    mount_request_with(record, EstateEncryptionConfig::plaintext())
}

/// Mounts `record` and returns the mount, or panics with the open's error.
pub(super) fn expect_mount(registry: &EstateRegistry, record: &EstateRecord) -> OpenEstate {
    expect_mount_request(registry, record, mount_request(record))
}

/// Mounts `record` through `request` and returns the mount, or panics with the
/// open's error.
pub(super) fn expect_mount_request(registry: &EstateRegistry, record: &EstateRecord, request: RuntimeEstate) -> OpenEstate {
    match registry.open_mount(request) {
        Ok(mount) => mount,
        Err(message) => panic!("the mount of {} must open: {message}", record.directory.display()),
    }
}

/// Mounts `record` and returns the refusal text. A mount that opens is closed
/// again before the panic, so a failing test leaves nothing open.
pub(super) fn expect_mount_refusal(registry: &EstateRegistry, record: &EstateRecord) -> String {
    expect_mount_request_refusal(registry, record, mount_request(record))
}

/// Mounts `record` through `request` and returns the refusal text. A mount that
/// opens is closed again before the panic, so a failing test leaves nothing open.
pub(super) fn expect_mount_request_refusal(registry: &EstateRegistry, record: &EstateRecord, request: RuntimeEstate) -> String {
    match registry.open_mount(request) {
        Ok(mount) => {
            close_mount(registry, &mount);
            panic!("the mount of {} must be refused, but it opened", record.directory.display());
        }
        Err(message) => message,
    }
}

/// Closes a mount the test opened, so its connection is released before the test
/// reads the file.
pub(super) fn close_mount(registry: &EstateRegistry, mount: &OpenEstate) {
    registry
        .coord
        .lock()
        .unwrap()
        .close(&mount.handle)
        .expect("the mount closes");
}

/// The embedding provider the open estate's manifest names, read back through its
/// coordinator. `provision_default_encoder_if_absent` writes the encoder's id under
/// that key when the manifest names none, so `Some` with the encoder's id marks a
/// provisioned default encoder, and `None` means the open left the key unset.
pub(super) fn provisioned_provider(estate: &OpenEstate) -> Option<String> {
    estate
        .coord
        .lock()
        .unwrap()
        .provisioned_embedding_provider(&estate.handle)
        .expect("the embedding provider key reads back through the open estate")
}

/// Opens `path` as a serve estate and returns the registry, or panics with the
/// open's error.
pub(super) fn expect_serve_open(path: &str) -> EstateRegistry {
    match EstateRegistry::new_sqlite_with(path, OWNER, EstateOpening { install_key_backup: Some(backup_for_path(path)), ..EstateOpening::REGISTERED }, EstateEncryptionConfig::plaintext()) {
        Ok(registry) => registry,
        Err(message) => panic!("the serve open of {path} must open: {message}"),
    }
}

/// Opens `path` as a serve estate and returns the refusal text.
pub(super) fn expect_serve_refusal(path: &str) -> String {
    match EstateRegistry::new_sqlite_with(path, OWNER, EstateOpening { install_key_backup: Some(backup_for_path(path)), ..EstateOpening::REGISTERED }, EstateEncryptionConfig::plaintext()) {
        Ok(_registry) => panic!("the serve open of {path} must be refused, but it opened"),
        Err(message) => message,
    }
}

/// Serves `request` through `ServerConfig::for_estate` and returns the config, or
/// panics with the open's error.
pub(super) fn expect_serve_estate(record: &EstateRecord, request: RuntimeEstate) -> ServerConfig {
    match ServerConfig::for_estate(request) {
        Ok(config) => config,
        Err(message) => panic!("the serve open of {} must open: {message}", record.directory.display()),
    }
}

/// Serves `request` through `ServerConfig::for_estate` and returns the refusal text. A
/// serve open that succeeds fails the test.
pub(super) fn expect_serve_estate_refusal(record: &EstateRecord, request: RuntimeEstate) -> String {
    match ServerConfig::for_estate(request) {
        Ok(_config) => panic!("the serve open of {} must be refused, but it opened", record.directory.display()),
        Err(message) => message,
    }
}

/// The reason a plaintext request gives when the file is not a plaintext SQLite
/// database: the file is encrypted, or it is not a database at all.
pub(super) const REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT: &str = "the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.";

/// The reason an encrypted request gives when the file is a plaintext SQLite database and no
/// install key (`db.key`) sits beside it. With a key beside it the file is in the
/// encryption-pending state (S-208) and the request is admitted, so this reason does not apply.
pub(super) const REASON_ENCRYPTED_REQUEST_ON_PLAINTEXT: &str = "the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.";

/// The posture refusal for `path`: the same prefix as the stamp refusal, then the
/// posture reason in place of the chain's error.
pub(super) fn posture_refusal(path: &str, reason: &str) -> String {
    format!("aria-mcp: cannot open SQLite estate at {path:?}: {reason}")
}
