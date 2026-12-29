/// The parsed result of a `get_drawer` fetch: the drawer id and full verbatim
/// content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalaceFetchedDrawer {
    /// The drawer id (echoed by `get_drawer`).
    pub drawer_id: String,
    /// The full verbatim content as stored.
    pub content: String,
}
