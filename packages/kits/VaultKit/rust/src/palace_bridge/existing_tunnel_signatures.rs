use std::collections::HashSet;

use genius_locus_kit::handle::EstateHandle;
use locus_kit::tunnel_operational::TunnelKind;

use super::PalaceBridge;
use crate::drawer_mapping::DrawerMapping;
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;

impl PalaceBridge {
    pub(super) fn existing_tunnel_signatures(
        &self,
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        wings: &HashSet<String>,
    ) -> Result<HashSet<Vec<u8>>, VaultKitError> {
        let mut sigs = HashSet::new();
        for wing in wings {
            let tunnels = coordinator
                .recall_tunnels(handle, wing)
                .map_err(verb_dispatch_failure)?;
            for t in tunnels.into_iter().filter(|t| t.kind == TunnelKind::References) {
                sigs.insert(DrawerMapping::tunnel_signature(
                    &t.source_wing,
                    &t.source_room,
                    &t.target_room,
                    &t.label,
                    TunnelKind::References,
                ).into_bytes());
            }
        }
        Ok(sigs)
    }
}
