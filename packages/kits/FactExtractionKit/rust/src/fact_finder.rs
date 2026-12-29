//! The routed entry (contract C16 v3), the finder member kinds, and the list
//! order the span-list selectors write. Swift twin:
//! `Sources/FactExtractionKit/FactTemplateFinding.swift`, `FactFinderMember.swift`
//! and `FactFinderList.swift`. The finder router itself is
//! `fact_router.rs`.

mod fact_finder_member;
mod fact_template_finding;
mod ordered_findings;

pub use fact_finder_member::FactFinderMember;
pub use fact_template_finding::FactTemplateFinding;
pub use ordered_findings::ordered_findings;
