use std::sync::OnceLock;
use crate::focused_template_router::{TemplateChoice,TemplateQuestionBank};

pub(super) fn choices()-> &'static [TemplateChoice] {
    static C:OnceLock<Vec<TemplateChoice>>=OnceLock::new();
    C.get_or_init(||{
        let bank=TemplateQuestionBank::standard();bank.validate().expect("compiled focused template registry");
        bank.groups.into_iter().flat_map(|g|g.choices).collect()
    })
}
