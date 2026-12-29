use persistence_kit::row_key_derivation::id_spellings_from_text;
use uuid::Uuid;

use crate::drawer_fingerprint::uuid_text;

/// Both spellings of `id`: uppercase (Swift's form), then lowercase (this
/// port's form), from PersistenceKit's [`id_spellings_from_text`] given the
/// uppercase text. A UUID with no hex letter has one spelling, returned once.
pub fn id_spellings(id: &Uuid) -> Vec<String> {
    id_spellings_from_text(&uuid_text(id))
}
