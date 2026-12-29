use super::*;
use locus_kit::tunnel_operational::TunnelLifecycle;
use persistence_kit::{Column, StorageError, StoragePredicate};

impl EstateCoordinator {
    pub fn topology_change_signature(
        &self,
        handle: &EstateHandle,
    ) -> Result<String, VerbDispatchError> {
        let storage = match (self.registry.get(handle), self.storages.get(handle)) {
            (Some(_), Some(storage)) => storage,
            _ => return Ok("0,0,0,0,0,0,0,0,0,0,0".to_string()),
        };
        signature_counts(self.estate_for_verb(handle)?, storage.as_ref())
            .map(|counts| counts.iter().map(usize::to_string).collect::<Vec<_>>().join(","))
            .map_err(|e| remap("topologyChangeSignature", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}

fn signature_counts(estate: &Estate, storage: &dyn Storage) -> Result<Vec<usize>, LocusKitError> {
    let mut counts = vec![
        storage.audit_log().count().map_err(LocusKitError::Storage)?,
        estate.count_tunnel_rows()?,
        estate.count_kg_fact_rows()?,
    ];
    counts.extend(tunnel_state_counts(storage).map_err(LocusKitError::Storage)?);
    counts.push(estate.count_node_rows()?);
    counts.push(estate.count_tombstoned_node_rows()?);
    Ok(counts)
}

fn tunnel_state_counts(storage: &dyn Storage) -> Result<Vec<usize>, StorageError> {
    let bitmap = || Column::new("tunnels", "operationalBitmap");
    let flag = |mask| StoragePredicate::BitmaskAll { column: bitmap(), mask };
    let lifecycle = |state: TunnelLifecycle| StoragePredicate::BitwiseEq {
        column: bitmap(),
        expected: (state as i64) << 3,
        mask: 0b111 << 3,
    };
    let rows = storage.row_store();
    [
        flag(Tunnel::IS_RETIRED_BIT),
        flag(Tunnel::IS_ENDORSED_BIT),
        flag(Tunnel::IS_CONTESTED_BIT),
        lifecycle(TunnelLifecycle::Proposed),
        lifecycle(TunnelLifecycle::Superseded),
        lifecycle(TunnelLifecycle::Withdrawn),
    ]
    .iter()
    .map(|filter| rows.count("tunnels", Some(filter)))
    .collect()
}
