/// The header values the server acts on; `None` when the head names no such field.
#[derive(Debug, Default, PartialEq)]
pub(super) struct HeaderFields {
    pub(super) host: Option<String>,
    pub(super) origin: Option<String>,
    pub(super) accept: Option<String>,
}
