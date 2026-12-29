//! The finder loop of ai-model-lab's `docs/reference/loop-finder-handover.md`
//! (c49590de): its parameters, read from a package's `finder_loop.json`, and
//! the pure steps from a memory's text to the extractor's payloads (words,
//! first wave, peaks, shrink, blocks, packing). Scores and token counts come
//! from the caller's closures; nothing here does I/O. Text offsets count
//! Unicode scalars (`char`s), and kinds order by code point (`str` order).
//! Swift twin: `FactFinderLoop.swift`; shared vectors
//! `Tests/Conformance/finder_loop_vectors_smallest3.json`. The product does
//! not call the loop.

mod blocks;
mod eps;
mod fact_finder_drop_rule;
mod fact_finder_loop_ask;
mod fact_finder_loop_block;
mod fact_finder_loop_parameters;
mod fact_finder_loop_payload;
mod fact_finder_loop_peak;
mod fact_finder_loop_result;
mod fact_finder_loop_shrink;
mod fact_finder_loop_window;
mod fact_finder_loop_word;
mod fact_finder_peak_mode;
mod fact_finder_shrink_sides;
mod first_wave;
mod joiner;
mod pack;
mod parameter_checks;
mod peaks;
mod run;
mod shrink;
mod support;
mod words;

pub use blocks::blocks;
pub use eps::EPS;
pub use fact_finder_drop_rule::FactFinderDropRule;
pub use fact_finder_loop_ask::FactFinderLoopAsk;
pub use fact_finder_loop_block::FactFinderLoopBlock;
pub use fact_finder_loop_parameters::FactFinderLoopParameters;
pub use fact_finder_loop_payload::FactFinderLoopPayload;
pub use fact_finder_loop_peak::FactFinderLoopPeak;
pub use fact_finder_loop_result::FactFinderLoopResult;
pub use fact_finder_loop_shrink::FactFinderLoopShrink;
pub use fact_finder_loop_window::FactFinderLoopWindow;
pub use fact_finder_loop_word::FactFinderLoopWord;
pub use fact_finder_peak_mode::FactFinderPeakMode;
pub use fact_finder_shrink_sides::FactFinderShrinkSides;
pub use first_wave::first_wave;
pub use joiner::JOINER;
pub use pack::pack;
pub use peaks::peaks;
pub use run::run;
pub use shrink::shrink;
pub use words::words;
