//! `Inner::nest_rollback`: roll back one transaction level.

use super::*;

impl Inner {
    /// Roll back the innermost transaction bracket.
    ///
    /// Depth 1 → `ROLLBACK` (discards the entire outer `BEGIN IMMEDIATE`).
    /// Depth ≥ 2 → `ROLLBACK TO SAVEPOINT tx_{depth-1}` followed by
    /// `RELEASE SAVEPOINT tx_{depth-1}`, which discards only the innermost
    /// savepoint's changes and collapses it back into its parent bracket.
    ///
    /// `ROLLBACK TO` alone re-opens the savepoint (SQLite spec § 3.5.3);
    /// `RELEASE` is required to fully close it, leaving the parent
    /// transaction open for subsequent work.
    ///
    /// If `ROLLBACK TO` fails, the level's rows may still be there, so the
    /// savepoint is NOT released into its parent: the transaction is marked
    /// `poisoned` and the outer COMMIT refuses and rolls everything back.
    pub(super) fn nest_rollback(&mut self) {
        if self.tx_depth == 0 {
            // Mismatched rollback — defensive no-op; the caller has a bug.
            return;
        }
        self.tx_depth -= 1;
        // This level's writes are undone, so are their notifications.
        let mark = self.change_marks.pop().unwrap_or(0);
        self.pending_changes.truncate(mark);
        let declaration_mark = self.table_declaration_undo_marks.pop().unwrap_or(0);
        // Reverse write order restores declarations before any earlier owner
        // rename. Registration-identity checks preserve later ungated registrations,
        // including identical layouts; each level consumes only its own entries.
        let undos = self.table_declaration_undos.split_off(declaration_mark);
        for undo in undos.into_iter().rev() {
            match undo {
                TableDeclarationUndo::OwnershipRename {
                    tables,
                    old_kit_id,
                    new_kit_id,
                } => {
                    for table in tables {
                        if let Some(owner) = self.table_kit_ids.get_mut(&table) {
                            // Only undo this rename's destination owner; a missing
                            // entry or a different kit's ownership stays untouched.
                            if *owner == new_kit_id {
                                *owner = old_kit_id.clone();
                            }
                        }
                    }
                }
                TableDeclarationUndo::Declarations {
                    prev_schema,
                    prev_owners,
                    prev_identities,
                    written_schema,
                    written_owners,
                    written_identities,
                } => {
                    restore_table_declarations(
                        self, prev_schema, prev_owners, prev_identities,
                        written_schema, written_owners, written_identities,
                    );
                }
            }
        }
        if self.tx_depth == 0 {
            // After the transaction ended underneath the block, SQLite has no
            // transaction left to roll back; declaration and ownership undo still ran.
            let _ = self.conn.execute_batch("ROLLBACK");
            self.poisoned = false;
            self.ended = false;
        } else {
            let rollback_to = format!("ROLLBACK TO SAVEPOINT tx_{}", self.tx_depth);
            let release = format!("RELEASE SAVEPOINT tx_{}", self.tx_depth);
            if self.conn.execute_batch(&rollback_to).is_err() {
                // The level's rows may still be in the transaction: poison it so the outer
                // COMMIT refuses (see `poisoned`), and do not RELEASE them into the
                // enclosing level.
                self.poisoned = true;
            } else {
                let _ = self.conn.execute_batch(&release);
            }
        }
    }
}
