//! The Tiny extractor's bench workload for `mootai bench` (ModelRuntimeKit's
//! `model_bench`). Swift twin: `TinyExtractionBench`.

mod bench_extraction;
mod bench_prompt_tokens;

pub use bench_extraction::bench_extraction;
pub use bench_prompt_tokens::BENCH_PROMPT_TOKENS;
