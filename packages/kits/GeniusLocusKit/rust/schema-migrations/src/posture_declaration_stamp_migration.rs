//! Offline 1.18 → 1.19, the posture-declaration stamp hop: stamps 1.19 and
//! writes nothing else.
//!
//! Why: format 1.19 marks that an estate declares its at-rest posture only by an
//! owner's choice. A stamp below 1.19 may carry a plaintext declaration made
//! without an owner's choice for a database file absent at declaration time.
//! The hop does not read, judge or rewrite any posture: it only moves the stamp,
//! so that an estate stamped 1.19 is one the owner's own declaration governs.
//! GeniusLocusKit reads no posture from the stamp.
//!
//! A 1.18 stamp is stamped 1.19; a 1.19 stamp is a no-op and writes nothing.
//! Any other stamp, or no stamp, is refused before any write, so a 1.17 estate
//! never reaches this hop without the tombstone hop having run first (the chain
//! orders them).

mod migrate_posture_declaration_stamp;
mod posture_declaration_stamp_migration_error;
mod posture_declaration_stamp_migration_report;

pub use migrate_posture_declaration_stamp::migrate_posture_declaration_stamp;
pub use posture_declaration_stamp_migration_error::PostureDeclarationStampMigrationError;
pub use posture_declaration_stamp_migration_report::PostureDeclarationStampMigrationReport;
