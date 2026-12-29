//! `session_action`: a session's id and its first action's id.

use serde_json::Value;
use uuid::Uuid;

use super::id::id;

pub fn session_action(session: &Value) -> (Uuid, Uuid) { (id(&session["id"]), id(&session["actions"][0]["id"])) }
