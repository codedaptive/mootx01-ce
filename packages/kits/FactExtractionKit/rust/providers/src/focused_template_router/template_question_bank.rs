//! `TemplateQuestionBank`: the embedded question bank and its checks.
use serde::{Deserialize,Serialize};
use std::collections::BTreeSet;
use super::QuestionGroup;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TemplateQuestionBank {
    pub id: String,
    pub version: u32,
    pub groups: Vec<QuestionGroup>,
}
impl TemplateQuestionBank {
    pub fn standard() -> Self {
        serde_json::from_str(include_str!("../focused_template_questions.json"))
            .expect("embedded question bank")
    }
    pub fn validate(&self) -> Result<(), String> {
        let mut groups = BTreeSet::new();
        let mut choices = BTreeSet::new();
        let mut templates = BTreeSet::new();
        if self.groups.is_empty() || self.groups.len() > 20 {
            return Err("question bank must contain 1..20 groups".into());
        }
        for g in &self.groups {
            if !groups.insert(&g.id) || g.choices.is_empty() || g.choices.len() > 23 {
                return Err("invalid group".into());
            }
            for c in &g.choices {
                c.validate()?;
                if !choices.insert(&c.id)
                    || !templates.insert(&c.template_id)
                    || c.id == "none"
                    || c.id == "uncertain"
                {
                    return Err("invalid choice".into());
                }
            }
        }
        Ok(())
    }
}
