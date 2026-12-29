//! `RecallSkim`: the skim projection's wire shape.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecallSkim {
    pub text: String,
    pub complete: bool,
    #[serde(rename = "budgetHonored")]
    pub budget_honored: bool,
    pub savings: String,
}
