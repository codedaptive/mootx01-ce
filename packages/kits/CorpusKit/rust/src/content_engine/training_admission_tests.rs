// codechi:test zit
use super::CorpusContentEngine;

#[test]
fn provider_training_parallelism_uses_cpu_when_memory_allows() {
    let workers = CorpusContentEngine::provider_training_parallelism_with_budget(
        2_000,
        4,
        128u64 * 1_024 * 1_024 * 1_024,
        18,
    );
    assert_eq!(workers, 4);

    let constrained = CorpusContentEngine::provider_training_parallelism_with_budget(
        98_118,
        4,
        16u64 * 1_024 * 1_024 * 1_024,
        18,
    );
    assert_eq!(constrained, 1);
}
