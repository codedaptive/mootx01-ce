//! Output-only skim projection. Call only after the existing read gates.

mod recall_skim_type;
mod render;

pub use recall_skim_type::RecallSkim;
pub use render::render;

#[cfg(test)]
mod render_tests;
