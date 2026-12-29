// codechi:test rit
use model_runtime_kit::compile_ahead::CompileOutcome::{AlreadyCompiled, BarredByEngineRefusal, Compiled, Failed, NothingToCompile};
use model_runtime_kit::ModelComputeUnit::{Cpu, Gpu, NeuralEngine};

use super::{announce_line, unit_line};

#[test]
fn compile_lines_read_as_the_contract_spells_them() {
    assert_eq!(announce_line("judge-x", NeuralEngine), "compiling judge-x on neural-engine");
    assert_eq!(announce_line("judge-x", Cpu), "compiling judge-x on cpu");
    let rows = [
        ("judge-x", NeuralEngine, Compiled, "judge-x on neural-engine: compiled"),
        ("judge-x", Gpu, AlreadyCompiled, "judge-x on gpu: already compiled"),
        ("judge-x", Cpu, NothingToCompile, "judge-x on cpu: nothing to compile"),
        ("judge-x", Gpu, BarredByEngineRefusal, "judge-x on gpu: barred by an engine refusal"),
        ("pkg-dir", Gpu, Failed("not hosted".into()), "pkg-dir on gpu: failed, not hosted"),
    ];
    for (model, unit, outcome, expected) in rows {
        assert_eq!(unit_line(model, unit, &outcome), expected);
    }
}
