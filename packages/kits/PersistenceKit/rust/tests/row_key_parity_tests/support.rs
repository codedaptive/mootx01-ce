//! Shared vectors for the row-key parity tests: the kit and table names, row ids, `row_id` forms and junk.

use persistence_kit::{ColumnDeclaration, TypedValue};
use std::time::Duration;
use uuid::Uuid;

/// The kit id every fixture opens under.
pub(super) const KIT: &str = "RowKeyParityKit";

/// The declared table with `primaryKey: []`. Its columns are `row_id` (when the
/// vector has one), `name` and `v`.
pub(super) const DECLARED: &str = "keyless_row_id";

/// The undeclared table name InMemory is asked to write. InMemory keeps no
/// undeclared tables, so the name is never created there.
pub(super) const UNDECLARED_ON_INMEMORY: &str = "keyless_undeclared";

/// The longest wait for one change that must arrive. A change that a write has
/// already emitted is in the channel before the write returns, so this bound only
/// matters when a check fails and a change is missing.
pub(super) const CHANGE_WAIT: Duration = Duration::from_secs(10);

/// The UUID every vector writes as `row_id`. Its `Uuid` value, its lowercase text
/// and its uppercase text all decode to it under B-11.
pub(super) fn row_uuid() -> Uuid {
    Uuid::from_u128(0x6f1d_2c3b_4a59_4e78_9abc_def0_1234_5678)
}

/// A second UUID, distinct from `row_uuid`. Update vectors rewrite a key to it, so a
/// change that still announces the old key is visible as a wrong value.
pub(super) fn other_uuid() -> Uuid {
    Uuid::from_u128(0x7a2e_3d4c_5b6a_4f89_abcd_ef01_2345_6789)
}

/// How a decodable `row_id` is written. B-11 accepts a `.uuid` value, and text that
/// is exactly 36 bytes of hyphenated UUID text in either case.
#[derive(Clone, Copy, Debug)]
pub(super) enum Form {
    Uuid,
    Lower,
    Upper,
}

impl Form {
    pub(super) const ALL: [Form; 3] = [Form::Uuid, Form::Lower, Form::Upper];

    /// The value written for this form, for `row_uuid`.
    pub(super) fn value(self) -> TypedValue {
        self.value_of(row_uuid())
    }

    /// The value written for this form, for the UUID `id`.
    pub(super) fn value_of(self, id: Uuid) -> TypedValue {
        match self {
            Form::Uuid => TypedValue::Uuid(id),
            Form::Lower => TypedValue::Text(id.to_string()),
            Form::Upper => TypedValue::Text(id.to_string().to_uppercase()),
        }
    }

    /// The `row_id` column for this form. PostgreSQL rejects a text bind on a UUID
    /// column and a UUID bind on a TEXT column, so the column type follows the form.
    pub(super) fn column(self) -> ColumnDeclaration {
        self.column_named("row_id")
    }

    /// A column named `name` whose type follows this form, as `column` does for `row_id`.
    pub(super) fn column_named(self, name: &str) -> ColumnDeclaration {
        match self {
            Form::Uuid => ColumnDeclaration::uuid(name),
            Form::Lower | Form::Upper => ColumnDeclaration::text(name),
        }
    }
}

/// A `row_id` that does not decode under B-11: an integer, empty text, text that is
/// not a UUID, and null. The column is nullable so null can be written.
#[derive(Clone, Copy, Debug)]
pub(super) enum Junk {
    Int,
    Empty,
    Word,
    Null,
}

impl Junk {
    pub(super) const ALL: [Junk; 4] = [Junk::Int, Junk::Empty, Junk::Word, Junk::Null];

    /// The value written for this shape.
    pub(super) fn value(self) -> TypedValue {
        match self {
            Junk::Int => TypedValue::Int(7),
            Junk::Empty => TypedValue::Text(String::new()),
            Junk::Word => TypedValue::Text("x".to_string()),
            Junk::Null => TypedValue::Null,
        }
    }

    /// The `row_id` column for this shape: an integer column for an integer, TEXT
    /// otherwise.
    pub(super) fn column(self) -> ColumnDeclaration {
        match self {
            Junk::Int => ColumnDeclaration::int("row_id").nullable(),
            Junk::Empty | Junk::Word | Junk::Null => ColumnDeclaration::text("row_id").nullable(),
        }
    }
}
