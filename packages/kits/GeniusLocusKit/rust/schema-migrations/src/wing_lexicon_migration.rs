//! Offline 1.11 to 1.12 wing PPMI schema capsule. No historical text or
//! provider generation is backfilled; the resident trains from current Locus.

mod migrate_wing_lexicon;
mod wing_lexicon_migration_error;

pub use migrate_wing_lexicon::migrate_wing_lexicon;
pub use wing_lexicon_migration_error::WingLexiconMigrationError;
