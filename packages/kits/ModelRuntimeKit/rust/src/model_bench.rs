//! The bench workload (MODELRUNTIMEKIT_SPEC § The model worker program,
//! bench): a fixed number of calls to one hosted model, timed with the clock it
//! is given (the caller passes `Instant::now`; nothing here reads a clock
//! itself). The process fields of the report are the executable's.

mod model_bench_stack_sample;
mod model_bench_report;
mod after_load;
mod bench_plan;
mod bench_plan_impl;
mod run;
mod percentile;
mod encoder;
mod pair;
mod classifier;
#[cfg(test)]
mod tests;

pub use model_bench_stack_sample::*;
pub use model_bench_report::*;
pub use after_load::*;
pub use bench_plan::*;
pub use run::*;
pub use percentile::*;
pub use encoder::*;
pub use pair::*;
pub use classifier::*;
#[cfg(test)]
use std::sync::atomic::AtomicBool;
#[cfg(test)]
use std::time::Instant;
#[cfg(test)]
use crate::{HostedTextKind, ModelHost};
