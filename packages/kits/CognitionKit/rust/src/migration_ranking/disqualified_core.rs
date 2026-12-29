/// A disqualified plan.
#[derive(Debug, Clone, PartialEq)]
pub struct DisqualifiedCore {
    pub name: String,
    pub lost_concepts: Vec<String>,
}
