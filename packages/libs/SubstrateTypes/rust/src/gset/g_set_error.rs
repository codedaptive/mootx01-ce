/// Errors from attempts to change a log's content for an existing entry id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GSetError {
    /// The supplied id already identifies an entry with different content.
    IdCollision {
        /// The conflicting 32-byte entry id.
        id: [u8; 32],
    },
}
