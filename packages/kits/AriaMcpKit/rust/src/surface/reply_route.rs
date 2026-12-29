//! How a typed result becomes its success reply.

use serde_json::Value;

use crate::v2::write_confirmation::V2WriteConfirmation;

/// A write's confirmation builder: the call's arguments and the result's wire
/// data in, the reply's data and text out.
pub(super) type ConfirmationBuilder = fn(&Value, &Value) -> V2WriteConfirmation;

/// The route of one result: `AsIs` replies with the result's data as it is and
/// this text (a read, or a write with no receipt to project); `Write` replies
/// with what the write's confirmation builder keeps.
pub(super) enum ReplyRoute {
    AsIs(String),
    Write(ConfirmationBuilder),
}

impl ReplyRoute {
    /// The reply's data and text for `server` (the result's wire data), with
    /// the call's `arguments` for a write.
    pub(super) fn reply(self, arguments: &Value, server: Value) -> (Value, String) {
        match self {
            Self::AsIs(text) => (server, text),
            Self::Write(build) => {
                let reply = build(arguments, &server);
                (reply.data, reply.text)
            }
        }
    }
}
