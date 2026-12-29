//! The estate preferences table (`estate_preference_table.rs`):
//!
//! - rows: an estate without the table reads every row unset (a remove never
//!   creates it); set, read back, overwrite and remove; a row a later build
//!   wrote is skipped; the row keys are the Swift twin's.
//! - protection: on a full-database (SQLCipher) estate and on a row-encryption
//!   estate the stored bytes never hold the plain value; on a plaintext estate
//!   (the unencrypted mode) they do, which is what makes the two checks
//!   discriminate; an encrypted file opened without its key refuses rather than
//!   reading or creating a plaintext table.
//! - jev rows: only `set_jev_judge` writes the switch and the key (the generic
//!   setter refuses them); each row written appends one audit event naming the
//!   row and the action, never the value, with the estate's UUID; other rows
//!   raise none.
//! - clear text: a key on a plaintext estate (in-memory included) is refused
//!   without the opt-in and stored with it; an encrypted estate needs none.
//! - timestamps: `updated_at` is the codec's whole-second text at the edge
//!   instants (K-279), from the generic write and the Jev write alike; the Jev
//!   audit event's HLC is the same clamped millisecond.
//!
//! - levels: a quality level row per fact kind: set, read back and overwrite;
//!   an unknown kind or level is refused with nothing written; the known kinds
//!   are the router config's templates.
//!
//! The secret is a canned fixture string, never a real key. Swift twin:
//! EstatePreferenceTableTests.swift.

mod clear_text;
mod jev_rows;
mod levels;
mod protection;
mod rows;
mod support;
mod timestamps;
