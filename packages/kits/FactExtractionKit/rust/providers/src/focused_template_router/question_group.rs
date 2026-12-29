//! `QuestionGroup`: one question of the bank and the templates it offers.
use serde::{Deserialize,Serialize};
use super::TemplateChoice;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct QuestionGroup {
    pub id: String,
    pub question: String,
    pub none_label: String,
    pub choices: Vec<TemplateChoice>,
}
