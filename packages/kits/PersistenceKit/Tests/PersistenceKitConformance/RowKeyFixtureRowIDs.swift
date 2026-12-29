// RowKeyFixtureRowIDs.swift

/// The `row_id` the row-key fixtures write. Its hex letters make the forms differ as text:
/// `UUID.uuidString` is uppercase, and the fixtures also write the value in lowercase.
let rowKeyFixtureRowID = "a1b2c3d4-e5f6-4789-8abc-def012345678"

/// A second `row_id` the row-key fixtures write, for an UPDATE that rewrites the key column
/// from `rowKeyFixtureRowID` to this value.
let rowKeyFixtureOtherRowID = "b2c3d4e5-f6a7-4890-9bcd-ef0123456789"
