//! Similar-recall recipe: the paraphrase door over the whole-record LSA lane.
//! Wraps `EstateCoordinator::similar_recall`. No fusion, no rerank.

mod run;
mod similar_recall_output;

pub use run::run;
pub use similar_recall_output::SimilarRecallOutput;

#[cfg(test)]
mod tests;
