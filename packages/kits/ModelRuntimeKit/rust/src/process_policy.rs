//! Process-wide model loading rules, set once by the process that hosts the
//! models before its first load. mootx01 sets none and keeps the defaults;
//! `mootai`, the model worker program (MODELRUNTIMEKIT_SPEC § The model worker
//! program), sets the engine refusal rule to `Wait`, the GPU-first models and
//! the ONNX Runtime intra-op thread count. The kits' ladders read it:
//! CorpusKit's `OnnxGraphSet` and LLMLingua's ONNX loader. Core AI exposes no
//! thread setting, so the intra-op thread count applies to ONNX Runtime alone.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::Mutex;

mod start_unit;
pub use start_unit::{set_start_unit, start_unit, starting_unit};
pub(crate) use start_unit::start_unit_reason;
mod start_unit_for;
pub use start_unit_for::start_unit_for;
#[cfg(test)]
mod start_unit_for_tests;
mod gpu_barred;
pub use gpu_barred::gpu_barred;
mod note_if_waiting;
pub use note_if_waiting::note_if_waiting;
#[cfg(test)]
mod wait_rule_tests;

/// What a load does when the Neural Engine refuses a model in this process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineRefusalRule {
    /// Walk on to the GPU, then the CPU, in this process (the compute ladder;
    /// the default).
    FallBack,
    /// Stop: the refused load fails (each ladder with its own refusal:
    /// CorpusKit's `EncoderError::EngineRefused`, LLMLingua's
    /// `RuntimeFailure::ResourceDenied`), and from then on no ladder that
    /// reaches the engine loads anything on the GPU in this process
    /// (`engine_refused_in_process`). A process that can be restarted
    /// (`mootai`) waits for a fresh process that starts the model GPU-first; a GPU
    /// load right after an engine refusal aborts the process inside Apple's MPSGraph.
    Wait,
}

static REFUSAL_RULE: AtomicU8 = AtomicU8::new(0);
/// Initial value 1: one intra-op thread for the ONNX sessions.
static INTRA_OP_THREADS: AtomicUsize = AtomicUsize::new(1);

/// The rule every engine load in this process follows.
pub fn engine_refusal_rule() -> EngineRefusalRule {
    if REFUSAL_RULE.load(Ordering::Acquire) == 1 { EngineRefusalRule::Wait } else { EngineRefusalRule::FallBack }
}

/// Set the rule for every later load in this process.
pub fn set_engine_refusal_rule(rule: EngineRefusalRule) {
    REFUSAL_RULE.store(matches!(rule, EngineRefusalRule::Wait) as u8, Ordering::Release);
}

/// The intra-op thread count of every ONNX Runtime session this process
/// creates after the call (the inter-op count stays 1: the graphs run one
/// node at a time). 1 unless set.
pub fn onnx_intra_op_threads() -> usize {
    INTRA_OP_THREADS.load(Ordering::Acquire)
}

/// Set the intra-op thread count for every later session; 0 is taken as 1.
pub fn set_onnx_intra_op_threads(threads: usize) {
    INTRA_OP_THREADS.store(threads.max(1), Ordering::Release);
}

static ENGINE_REFUSED: AtomicU8 = AtomicU8::new(0);

/// Note that the Neural Engine refused a model in this process (a ladder
/// under `Wait` calls this as it stops).
pub fn note_engine_refusal() {
    ENGINE_REFUSED.store(1, Ordering::Release);
}

/// Whether the Neural Engine has refused a model in this process under `Wait`.
pub fn engine_refused_in_process() -> bool {
    ENGINE_REFUSED.load(Ordering::Acquire) == 1
}

/// The refusal a ladder under `Wait` gives a GPU rung once the engine has
/// refused a model in this process (`engine_refused_in_process`).
pub const GPU_LOAD_BARRED: &str = "the Neural Engine refused a model earlier in this process, which loads nothing on the GPU after that; a fresh process runs it";

/// Whether a session error on an engine rung is the engine refusing under
/// contention: Core ML's "Failed to create MLModel" while building the
/// execution plan, which it gives when another process holds the engine.
pub fn is_coreml_contention(error: &str) -> bool {
    error.contains("Failed to create MLModel") && error.contains("execution plan")
}

/// LLMLingua's load label: the `--gpu-first` value that starts it at the GPU.
pub const LLMLINGUA_LOAD_LABEL: &str = "llmlingua";

static GPU_FIRST: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Models that start at the GPU in this process instead of the engine, by the
/// name the consumer loads them under: a hosted model's name (`ModelHost` checks
/// the name it was asked for), or for LLMLingua its load label
/// `LLMLINGUA_LOAD_LABEL` or its package id (the ONNX provider checks both).
/// `mootai` is restarted with a name here after the engine refused it
/// (`--gpu-first`). Empty unless set.
pub fn gpu_first_models() -> BTreeSet<String> {
    GPU_FIRST.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
}

/// Set the GPU-first models for every later load in this process.
pub fn set_gpu_first_models(models: BTreeSet<String>) {
    *GPU_FIRST.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = models;
}

#[cfg(test)]
pub(crate) static GPU_FIRST_TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;

    /// The defaults are mootx01's: the ladder walks on, one intra-op thread.
    /// (Tests never set the process rule: sessions opened by other tests in
    /// this process read it.)
    #[test]
    fn the_defaults_keep_the_compute_ladder_and_one_thread() {
        let _guard = GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        assert_eq!(engine_refusal_rule(), EngineRefusalRule::FallBack);
        assert_eq!(onnx_intra_op_threads(), 1);
        assert!(gpu_first_models().is_empty());
        assert!(is_coreml_contention("x.onnx: Failed to create MLModel, error: Failed to build the model execution plan using a model"));
        assert!(!is_coreml_contention("x.onnx: no such file"));
    }
}
