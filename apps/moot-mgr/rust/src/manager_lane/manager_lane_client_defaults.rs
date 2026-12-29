//! The production seams of `ManagerLaneClient`: the published lane port, the TCP transport,
//! PBKDF2 from SubstrateKernel (`derive_salted_password`) and the OS random generator.

use genius_locus_kit::estate_catalog::EstateCatalog;

use super::manager_lane_client::ManagerLaneClient;
use super::manager_lane_port_file::ManagerLanePortFile;
use super::scram_constants::KEY_BYTE_COUNT;
use super::tcp_manager_lane_transport::TcpManagerLaneTransport;

impl ManagerLaneClient {
    /// The client moot-mgr runs with. The port is read from
    /// `<configuration directory>/manager-lane.port` on each action that reaches the lane.
    /// The derive gets the password already NFC-normalized by the client. A failed OS
    /// generator answers no bytes, which the client refuses as `Unavailable`.
    pub(crate) fn production() -> Self {
        ManagerLaneClient::new(
            Box::new(|| ManagerLanePortFile::read(&EstateCatalog::configuration_directory().join("manager-lane.port"))),
            Box::new(TcpManagerLaneTransport),
            Box::new(derive_salted_password),
            Box::new(|count| {
                let mut bytes = vec![0; count];
                match getrandom::getrandom(&mut bytes) {
                    Ok(()) => bytes,
                    Err(_) => Vec::new(),
                }
            }),
        )
    }
}

/// The lane's SaltedPassword: PBKDF2-HMAC-SHA256 of the password's UTF-8 bytes, 32 bytes.
pub(super) fn derive_salted_password(password: &str, salt: &[u8], iterations: u32) -> Option<[u8; KEY_BYTE_COUNT]> {
    // `derive_key` answers None only for 0 iterations or an output length of 0 or over its
    // limit. The client passes `ITERATIONS` (600,000, scram_constants.rs): `set_up` derives
    // with that constant before any server-first, and `connect` derives only after
    // `check_policy` has refused any server-first whose count is not it. The length is
    // `KEY_BYTE_COUNT` (32). A None would still take the client's existing `Unavailable`
    // refusal. The lane wipes no key material today, so the Vec is not wiped either.
    substrate_kernel::pbkdf2::derive_key(password.as_bytes(), salt, iterations, KEY_BYTE_COUNT)?.try_into().ok()
}
