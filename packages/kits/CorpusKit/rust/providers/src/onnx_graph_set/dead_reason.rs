use super::OnnxGraphSet;

impl OnnxGraphSet {
    pub(crate) fn dead_reason(&self) -> Option<String> {
        self.gate.dead_reason()
    }
}
