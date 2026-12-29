use super::{EstateIdentityKeyStore, InMemoryEstateIdentityKeyStore};
use crate::estate_types::EstateError;
use ed25519_dalek::SigningKey;
use uuid::Uuid;

impl EstateIdentityKeyStore for InMemoryEstateIdentityKeyStore {
    fn load_private_key(&self, estate_id: Uuid) -> Result<Option<SigningKey>, EstateError> {
        let keys = self.keys.lock().map_err(|_| EstateError::IdentityKeyStore("in-memory identity store lock poisoned".into()))?;
        Ok(keys.get(&estate_id).cloned())
    }

    fn store_private_key(&self, key: &SigningKey, estate_id: Uuid) -> Result<(), EstateError> {
        let mut keys = self.keys.lock().map_err(|_| EstateError::IdentityKeyStore("in-memory identity store lock poisoned".into()))?;
        match keys.entry(estate_id) {
            std::collections::hash_map::Entry::Occupied(_) => Err(EstateError::IdentityKeyExists { estate_id }),
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(key.clone());
                Ok(())
            }
        }
    }

    fn delete_private_key(&self, estate_id: Uuid) -> Result<(), EstateError> {
        let mut keys = self.keys.lock().map_err(|_| EstateError::IdentityKeyStore("in-memory identity store lock poisoned".into()))?;
        keys.remove(&estate_id);
        Ok(())
    }
}
