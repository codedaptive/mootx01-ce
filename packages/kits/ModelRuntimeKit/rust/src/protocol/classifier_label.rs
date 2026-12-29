use serde::{Deserialize, Serialize};

/// One label of a `classify` request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassifierLabel {
    pub id: String,
    pub text: String,
}
