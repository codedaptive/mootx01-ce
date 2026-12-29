/// The attribution fields `parse_pong` extracts from a `moot_estate_ping` pong payload.
pub(super) struct PongFields {
    pub(super) estate: Option<String>,
    pub(super) estate_id: Option<String>,
    pub(super) build: Option<String>,
    pub(super) advisories: Vec<String>,
}
