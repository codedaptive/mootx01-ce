use super::V2CallChain;

impl std::fmt::Debug for V2CallChain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("V2CallChain")
            .field("transform_hooks", &self.transform_chain.len())
            .field("ingress_hooks", &self.ingress_chain.len())
            .field("egress_hooks", &self.egress_chain.len())
            .finish_non_exhaustive()
    }
}
