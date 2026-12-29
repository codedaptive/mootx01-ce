// codechi:test rit
use super::count_sample;
use crate::mootai_test_support::arguments;
use crate::stress_arguments::stress_arguments;
use model_runtime_kit::model_bench;

#[test]
fn the_stress_child_holds_the_engine_and_the_sample_counts_the_call_graph_only() {
    assert_eq!(stress_arguments(&arguments("bench --kind encoder --gpu-first m --stress --repeat 2"), None),
        arguments("bench --kind encoder --hold --repeat 2"));
    let report = "Analysis of sampling mootai\nCall graph:\n  2 AGXMetal13_3  (in AGXMetal)\n  1 H11ANEServicesThread\n\n\
Total number in stack (recursive counted multiple times):\n  5 AGXMetal\nSort by top of stack:\n  9 IOGPU\n\
Binary Images:\n  0x1 com.apple.ANEServices AppleNeuralEngine\n";
    assert_eq!(count_sample(report), model_bench::ModelBenchStackSample { neural_engine_frames: 1, gpu_frames: 1 });
}
