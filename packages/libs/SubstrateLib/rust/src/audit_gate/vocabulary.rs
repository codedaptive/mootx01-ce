use super::FieldSlot;

mod vocabulary_impl;
mod freeze;
pub use freeze::freeze;

#[derive(Debug, Clone)]
pub struct Vocabulary {
    union: Vec<FieldSlot>, // validated; constructed only via freeze
}
