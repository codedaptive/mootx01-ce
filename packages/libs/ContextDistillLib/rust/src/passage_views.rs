//! Builds dependency-group passage views with stable lexical ordering, without
//! qualifying meaning. Whitespace remains in its original output slot.
//! Whole-group skims count UTF-8 bytes.

mod version;
mod char_classes;
mod passage_view_result;
mod passage_view_pair;
mod line_helpers;
mod groups;
mod render;
mod build_views;
mod order_reducer;
mod skim;

#[cfg(test)]
mod g16_behaviour_tests;

pub use version::VERSION;
pub use passage_view_result::PassageViewResult;
pub use passage_view_pair::PassageViewPair;
pub use build_views::build_views;
pub use order_reducer::order_reducer;
pub use skim::skim;
