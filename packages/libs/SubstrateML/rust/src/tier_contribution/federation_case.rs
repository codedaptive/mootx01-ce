// tier_contribution/federation_case.rs
//
// `FederationCase`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FederationCase {
    Household = 1,
    Fleet     = 2,
    Industry  = 3,
}
