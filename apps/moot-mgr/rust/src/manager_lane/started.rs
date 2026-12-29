//! A started manager-lane exchange, between `ManagerLaneClient::start` and `finish`.

use super::server_first::ServerFirst;

/// The exchange's id, the checked server-first message, and the client-first-bare message
/// the AuthMessage begins with.
pub(super) struct Started {
    pub(super) exchange: String,
    pub(super) server_first: ServerFirst,
    pub(super) client_first_bare: String,
}
