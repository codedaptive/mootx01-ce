//! The judge stage contract (contract 2.0.0 C17): the last stage of the
//! selector → Tiny → judge chain judges each candidate the parser accepted.
//! The on-device judge is a spam filter that scores and never decides: its
//! confidence becomes the stored fact's confidence, the estate's floor
//! (`fact_confidence_floor`) drops what is below it, and the user reviews the
//! provisional fact. The cloud Jev judge decides against its template group's
//! cut (`FactJudgment::Jev`). Every judge receives the source's access posture
//! (`FactSourceAccess`) and a judge that sends text off the device checks it
//! first. Swift twin: `Sources/FactExtractionKit/FactJudge.swift`.

mod fact_judge;
mod fact_judge_candidate;
mod fact_judge_source;
mod fact_judgment;
mod fact_source_access;
mod fact_source_access_default;

pub use fact_judge::FactJudge;
pub use fact_judge_candidate::FactJudgeCandidate;
pub use fact_judge_source::FactJudgeSource;
pub use fact_judgment::FactJudgment;
pub use fact_source_access::FactSourceAccess;
