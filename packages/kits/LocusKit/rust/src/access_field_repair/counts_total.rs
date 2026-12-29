use super::Counts;

impl Counts {
    pub fn total(&self) -> usize { self.drawers + self.kg_facts + self.tunnels }
}
