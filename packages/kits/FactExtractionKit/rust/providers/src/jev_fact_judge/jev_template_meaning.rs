use super::JEV_TEMPLATE_MEANINGS;

/// The meaning of `template`, `None` when it has none.
pub fn jev_template_meaning(template: &str) -> Option<&'static str> {
    JEV_TEMPLATE_MEANINGS.iter().find(|(name, _)| *name == template).map(|(_, meaning)| *meaning)
}
