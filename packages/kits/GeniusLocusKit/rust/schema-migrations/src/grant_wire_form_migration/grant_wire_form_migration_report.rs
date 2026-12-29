// What one grant wire-form hop run did.

/// What one run did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GrantWireFormMigrationReport {
    /// Rows rewritten from a legacy form.
    pub converted: usize,
    /// The ids of the rows left untouched because a column converts to
    /// neither form, in table order.
    pub unreadable_ids: Vec<String>,
}
