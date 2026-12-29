#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub drawers: usize,
    pub kg_facts: usize,
    pub tunnels: usize,
    pub forbidden_combinations: usize,
}
