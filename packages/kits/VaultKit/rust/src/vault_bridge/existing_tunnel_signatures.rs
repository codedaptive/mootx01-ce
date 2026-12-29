//! `VaultBridge::existing_tunnel_signatures`: the signatures of existing `.references` tunnels.

use super::VaultBridge;
use crate::drawer_mapping::DrawerMapping;
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::tunnel_operational::TunnelKind;
use std::collections::HashSet;

impl VaultBridge {
    pub(super) fn existing_tunnel_signatures(
        &self,
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        wings: &HashSet<String>,
    ) -> Result<HashSet<Vec<u8>>, VaultKitError> {
        let mut sigs: HashSet<Vec<u8>> = HashSet::new();
        for wing in wings {
            let tunnels = coordinator
                .recall_tunnels(handle, wing)
                .map_err(verb_dispatch_failure)?;
            for tunnel in tunnels.into_iter().filter(|t| t.kind == TunnelKind::References) {
                sigs.insert(DrawerMapping::tunnel_signature(
                    &tunnel.source_wing,
                    &tunnel.source_room,
                    &tunnel.target_room,
                    &tunnel.label,
                    TunnelKind::References,
                ).into_bytes());
            }
        }
        Ok(sigs)
    }
}
