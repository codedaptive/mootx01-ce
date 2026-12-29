use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use persistence_kit::storage::Storage;

use super::{EstateCoordinator, GeniusLocusKitError};

impl EstateCoordinator {
    /// `provision`'s source check, read only, in order: the stamp read on
    /// `store.storage()` refuses a stamped source; a store with no storage is
    /// refused, since the token cannot be matched to it; a token whose
    /// identity is not the source storage's is refused. Returns the source
    /// storage.
    pub(super) fn admit_new_source(
        new_database: &crate::estate_database_classifier::NewEstateDatabase,
        store: &dyn DrawerStore,
    ) -> Result<Arc<dyn Storage>, GeniusLocusKitError> {
        let refuse = |reason: String| GeniusLocusKitError::UnderlyingEstateFailure { reason };
        let source = store.storage();
        if let Some(source) = &source {
            let found = crate::estate_format::EstateFormatStore::new(Arc::clone(source))
                .read_if_present()
                .map_err(|error| refuse(format!("source database could not be classified: {error}")))?;
            if let Some(found) = found {
                return Err(refuse(format!("source database is not new: stamped {found}")));
            }
        }
        let source = source.ok_or_else(|| {
            refuse(
                "source database cannot be matched to the new-database token: the store exposes no storage"
                    .to_string(),
            )
        })?;
        if !new_database.is_for(source.as_ref()).map_err(|error| {
            refuse(format!("source database cannot be matched to the new-database token: {error}"))
        })? {
            return Err(refuse("the new-database token was minted for another database".to_string()));
        }
        Ok(source)
    }

    /// `provision`'s backing check, read only: whether the backing storage is
    /// new (`true`, laid out and stamped) or stamped current (`false`,
    /// attached). A backing that is the source storage (`Arc::ptr_eq`) is new,
    /// as the source is; its token is not read. A distinct backing with a
    /// token: a stamped backing is refused, then a token whose identity is not
    /// the backing storage's. A distinct backing without a token is classified
    /// and must be stamped `CURRENT`, or new (only a PostgreSQL or InMemory
    /// storage classifies as new). Every refusal is `UnderlyingEstateFailure`.
    pub(super) fn admit_backing(
        source: &Arc<dyn Storage>,
        backing: &Arc<dyn Storage>,
        new_database: Option<&crate::estate_database_classifier::NewEstateDatabase>,
    ) -> Result<bool, GeniusLocusKitError> {
        use crate::estate_database_classifier::{classify, EstateDatabaseState};
        let refuse = |reason: String| GeniusLocusKitError::UnderlyingEstateFailure { reason };
        if Arc::ptr_eq(source, backing) {
            return Ok(true);
        }
        let Some(new_database) = new_database else {
            return match classify(backing.as_ref()) {
                Ok(EstateDatabaseState::New(_)) => Ok(true),
                Ok(EstateDatabaseState::Stamped(found))
                    if found == crate::estate_format::EstateFormatVersion::CURRENT => Ok(false),
                Ok(other) => Err(refuse(format!("backing database is neither new nor current: {other}"))),
                Err(error) => Err(refuse(format!("backing database could not be classified: {error}"))),
            };
        };
        let found = crate::estate_format::EstateFormatStore::new(Arc::clone(backing))
            .read_if_present()
            .map_err(|error| refuse(format!("backing database could not be classified: {error}")))?;
        if let Some(found) = found {
            return Err(refuse(format!("backing database is not new: stamped {found}")));
        }
        if !new_database.is_for(backing.as_ref()).map_err(|error| {
            refuse(format!("backing database cannot be matched to the new-database token: {error}"))
        })? {
            return Err(refuse("the backing new-database token was minted for another database".to_string()));
        }
        Ok(true)
    }
}
