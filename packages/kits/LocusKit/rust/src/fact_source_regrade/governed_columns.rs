/// The columns the inbound rules read by name. SQLite matches column names
/// ignoring case, and a peer chooses the keys it sends, so a key equal to one
/// of these ignoring case but not exactly would be stored under the real column
/// while every rule that reads the exact name skips it.
pub const GOVERNED_COLUMNS: [&str; 5] = ["id", "sourceDrawerID", "adjectiveBitmap", "operationalBitmap", "content"];
