// lattice_scoring/lattice_score_batch_report.rs — LatticeScoreBatchReport, the counts of one scoring
// batch.

#[derive(Clone, Debug, Default)]
pub struct LatticeScoreBatchReport { pub scanned: usize, pub scored: usize, pub negative: usize, pub deferred: usize, pub waiting_resource:usize, pub waiting_resource_reason:Option<String> }
