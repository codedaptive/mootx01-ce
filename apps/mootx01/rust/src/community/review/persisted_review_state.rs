//! `PersistedReviewState`: the review sidecar's whole stored state, its
//! sessions by `<session id>@<unlock scope>` key.
//!
//! No test file of its own: a plain record with no behaviour.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::persisted_session::PersistedSession;

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedReviewState {
    pub sessions: BTreeMap<String, PersistedSession>,
}
