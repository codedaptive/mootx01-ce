//! Template definitions the Tiny adapter consumes.
//! The selector package reads `FactTemplateLibrary`, not these definitions.

mod question_group;
mod template_choice;
mod template_question_bank;

pub use question_group::QuestionGroup;
pub use template_choice::TemplateChoice;
pub use template_question_bank::TemplateQuestionBank;
