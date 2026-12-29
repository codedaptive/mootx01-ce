use crate::protocol::WorkerRequest;
use super::MootAIHosting;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HostingPart {
    Worker,
    SpanEncoder,
    PairScorer,
}

impl HostingPart {
    pub(super) fn serving(request: &WorkerRequest) -> Option<Self> {
        if request.extraction.is_some() || request.shaped_prompt.is_some() { return Some(Self::Worker); }
        if request.encode.is_some() { return Some(Self::SpanEncoder); }
        request.score.is_some().then_some(Self::PairScorer)
    }

    pub(super) fn of(self, hosting: &MootAIHosting) -> MootAIHosting {
        match self {
            Self::Worker => MootAIHosting { worker_arguments: hosting.worker_arguments.clone(), ..MootAIHosting::default() },
            Self::SpanEncoder => MootAIHosting { span_encoder: hosting.span_encoder.clone(), ..MootAIHosting::default() },
            Self::PairScorer => MootAIHosting { pair_scorer: hosting.pair_scorer.clone(), ..MootAIHosting::default() },
        }
    }
}
