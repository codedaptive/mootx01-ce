// codechi:test rit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use model_runtime_kit::compile_ahead::CompileOutcome;

use super::*;

#[test]
fn tiny_compile_loads_the_tiny_once_on_the_unit_under_nuextract() {
    let loads = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&loads);
    let compile = tiny_compile(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        Err(ModelHostError::Failed("x".into()))
    });
    assert_eq!(compile("nuextract", ModelComputeUnit::NeuralEngine), vec![ModelUnitCompile {
        model: "nuextract".into(),
        unit: ModelComputeUnit::NeuralEngine,
        outcome: CompileOutcome::Failed("x".into()),
    }]);
    assert_eq!(loads.load(Ordering::SeqCst), 1);
}
