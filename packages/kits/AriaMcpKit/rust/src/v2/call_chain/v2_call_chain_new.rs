use std::collections::HashSet;

use super::{IngressHook, PreDecodeHook, V2CallChain, V2CallChainError, V2ChainRegistration, V2EgressHook};

impl V2CallChain {
    /// Construct the chain from a list of registrations.
    ///
    /// Validation happens here; [`run_transform`](Self::run_transform),
    /// [`run_ingress`](Self::run_ingress) and [`run_egress`](Self::run_egress)
    /// never fail.
    ///
    /// # Errors
    ///
    /// - [`V2CallChainError::DuplicateConcernName`] if two registrations share a
    ///   concern name.
    /// - [`V2CallChainError::DuplicateTransformPosition`] if two transform hooks
    ///   share a declared position.
    /// - [`V2CallChainError::DuplicateIngressPosition`] if two ingress hooks
    ///   share a declared position.
    /// - [`V2CallChainError::DuplicateEgressPosition`] if two egress hooks share
    ///   a declared position.
    pub fn new(registrations: Vec<V2ChainRegistration>) -> Result<Self, V2CallChainError> {
        let mut seen_names = HashSet::new();
        for r in &registrations {
            if !seen_names.insert(r.concern_name.clone()) {
                return Err(V2CallChainError::DuplicateConcernName(r.concern_name.clone()));
            }
        }

        // Collect transform hooks, validating positions.
        let mut transform_entries: Vec<(i32, String, PreDecodeHook)> = Vec::new();
        let mut seen_transform_pos = HashSet::new();

        // Collect ingress hooks, validating positions.
        let mut ingress_entries: Vec<(i32, String, IngressHook)> = Vec::new();
        let mut seen_ingress_pos = HashSet::new();

        // Collect egress hooks, validating positions.
        let mut egress_entries: Vec<(i32, String, V2EgressHook)> = Vec::new();
        let mut seen_egress_pos = HashSet::new();
        let mut gating_concerns = HashSet::new();

        for r in registrations {
            if let Some((pos, hook)) = r.transform {
                if !seen_transform_pos.insert(pos) {
                    return Err(V2CallChainError::DuplicateTransformPosition(pos));
                }
                transform_entries.push((pos, r.concern_name.clone(), hook));
            }
            if let Some((pos, hook)) = r.ingress {
                if !seen_ingress_pos.insert(pos) {
                    return Err(V2CallChainError::DuplicateIngressPosition(pos));
                }
                ingress_entries.push((pos, r.concern_name.clone(), hook));
            }
            if let Some((pos, hook)) = r.egress {
                if !seen_egress_pos.insert(pos) {
                    return Err(V2CallChainError::DuplicateEgressPosition(pos));
                }
                if matches!(&hook, V2EgressHook::Gate(_)) {
                    gating_concerns.insert(r.concern_name.clone());
                }
                egress_entries.push((pos, r.concern_name, hook));
            }
        }

        transform_entries.sort_by_key(|(pos, _, _)| *pos);
        ingress_entries.sort_by_key(|(pos, _, _)| *pos);
        egress_entries.sort_by_key(|(pos, _, _)| *pos);

        Ok(Self {
            transform_chain: transform_entries.into_iter().map(|(_, n, h)| (n, h)).collect(),
            ingress_chain: ingress_entries.into_iter().map(|(_, n, h)| (n, h)).collect(),
            egress_chain: egress_entries.into_iter().map(|(_, n, h)| (n, h)).collect(),
            gating_concerns,
        })
    }
}
