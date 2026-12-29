//! The undo record for a table declaration registered inside a transaction.

use super::*;

/// An allocation shared only by snapshots of the same table registration.
/// Re-registering an identical layout gets a fresh allocation, so pointer
/// identity distinguishes it from the transaction's write during rollback.
pub(super) struct TableRegistrationIdentity;

/// Declaration and ownership changes made inside an open transaction level.
pub(super) enum TableDeclarationUndo {
    OwnershipRename {
        tables: Vec<String>,
        old_kit_id: String,
        new_kit_id: String,
    },
    Declarations {
        /// Snapshots preserve primary metadata, table order and indices,
        /// including the absence of a schema before its first registration.
        prev_schema: Option<SchemaDeclaration>,
        prev_owners: BTreeMap<String, String>,
        prev_identities: BTreeMap<String, Arc<TableRegistrationIdentity>>,
        /// Undo restores only this write's registration identity and owner;
        /// a later ungated registration survives even with an identical layout.
        written_schema: SchemaDeclaration,
        written_owners: BTreeMap<String, String>,
        written_identities: BTreeMap<String, Arc<TableRegistrationIdentity>>,
    },
}
