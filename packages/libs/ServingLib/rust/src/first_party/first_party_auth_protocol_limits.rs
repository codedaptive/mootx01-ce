use super::first_party_auth_protocol::FirstPartyAuthProtocol;

impl FirstPartyAuthProtocol {
    pub const NONCE_BYTE_COUNT: usize = 32;

    pub const SESSION_IDENTIFIER_BYTE_COUNT: usize = 16;

    pub const MAC_BYTE_COUNT: usize = 32;

    pub const MAX_CHALLENGES: usize = 128;

    pub const CHALLENGE_LIFETIME: u64 = 30;

    pub const MAX_SESSIONS: usize = 64;

    pub const SESSION_IDLE_TIMEOUT: u64 = 900;

    pub const SESSION_ABSOLUTE_TIMEOUT: u64 = 28_800;

    pub const REPLAY_WINDOW_WIDTH: u64 = 128;

    pub const HANDSHAKE_MAX_BODY_BYTES: usize = 8 * 1024;
}
