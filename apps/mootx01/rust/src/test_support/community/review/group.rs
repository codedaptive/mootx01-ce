//! `group`: a session's id, its first duplicate group's id and that group's
//! choice at `choice`.

use serde_json::Value;
use uuid::Uuid;

use super::id::id;

pub fn group(session: &Value, choice: usize) -> (Uuid, Uuid, Uuid) {
    (id(&session["id"]), id(&session["duplicateGroups"][0]["id"]), id(&session["duplicateGroups"][0]["choices"][choice]["id"]))
}
