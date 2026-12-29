pub(super) enum IngestAction {
    /// No usable id: file the body as a new row.
    CreateFresh,
    /// The row with this id is active for the same (slug, filename) with
    /// identical content: remove the file, leave the row.
    Matched(String),
    /// The row with this id is active for the same (slug, filename) but the
    /// content changed: the row is left untouched and the body is filed as
    /// its own new row at the row's own location. Field: row location.
    Replace(String),
}
