//! The reply builder of `V2DreamConfirmation`.
use serde_json::Value;

use super::{V2DreamConfirmation, V2WriteConfirmation};

impl V2DreamConfirmation {
    /// `server` is the completed cycle's receipt as wire data (the counts,
    /// `proposalsEmitted`, `dreamedTunnelPairs` and the optional association
    /// counts). Every value is the server's, so data is the receipt itself.
    /// Only a completed cycle carries a receipt; the other statuses reply as
    /// refusals, so the success text is fixed.
    pub fn render(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        V2WriteConfirmation { data: server.clone(), text: "Dreaming cycle completed.".to_owned() }
    }
}
