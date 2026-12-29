use ed25519_dalek::SigningKey;
use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;

/// Ephemeral identity custody for in-memory estates and explicit test injection.
///
/// Keys remain `SigningKey` values, so removal and drop zeroize their seeds.
#[derive(Default)]
pub struct InMemoryEstateIdentityKeyStore {
    pub(super) keys: Mutex<HashMap<Uuid, SigningKey>>,
}
