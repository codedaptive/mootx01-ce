//! The converter actually used by memory-get distilled reads.

mod converter;
mod render;

pub use converter::CONVERTER;
pub(crate) use render::render;

#[cfg(test)]
mod render_tests;
