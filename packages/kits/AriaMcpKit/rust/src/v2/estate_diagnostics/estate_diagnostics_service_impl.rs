use std::collections::BTreeMap;

// lattice_lib provides the pinned FDC recalculation version string used to
// determine whether the estate floor is current, stale, or missing.
use lattice_lib;

use crate::v2::codec::canonical_uuid;
use super::public_memories::public_memories;
use super::{
    EstateDiagnosticsAuthority, EstateDiagnosticsContext, EstateDiagnosticsFailure, EstateDiagnosticsOperation,
    EstateDiagnosticsRequest, EstateDiagnosticsService, EstateDrainData, EstateMapData, EstateMapRoom,
    EstateMapWing, EstatePingData, EstateRebuildData, EstateStatusData, EstateTimingData,
};

impl<P: EstateDiagnosticsAuthority> EstateDiagnosticsService<P> {
    pub fn new(authority: P) -> Self {
        Self { authority }
    }

    pub fn status(
        &self,
        request: EstateDiagnosticsRequest,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstateStatusData, EstateDiagnosticsFailure> {
        let (_, snapshot) = self.current(EstateDiagnosticsOperation::Status, request, context)?;
        let memory_count = snapshot.memory_count;
        let fact_count = snapshot.fact_count;
        let drains = snapshot.drains.clone();
        // Compute the fdc_recalculation field from the stored floor versus
        // the pinned recalculation version.
        let current_recalc = lattice_lib::Fdc::recalculation_version();
        let fdc_recalculation = match snapshot.fdc_floor.as_deref() {
            Some(floor) if floor == current_recalc.as_str() => "current".to_owned(),
            None => "missing".to_owned(),
            Some(_) => "stale".to_owned(),
        };
        Ok(EstateStatusData {
            estate_id: canonical_uuid(snapshot.estate_id),
            estate_name: snapshot.estate_name,
            memory_count,
            fact_count,
            fact_confidence_floor: snapshot.fact_confidence_floor,
            signals: Vec::new(),
            fdc_recalculation,
            drains,
            recall_trace_count: snapshot.recall_trace_count,
            sync_state: snapshot.sync_state,
            subjects_bearing: snapshot.subjects_bearing,
            subjects_eligible: snapshot.subjects_eligible,
            shared_content_migration: snapshot.shared_content_migration,
            version_skew: if context.version_skew.is_empty() { None } else { Some(context.version_skew.clone()) },
            update_available: context.update_advisory.clone(),
            encoders: snapshot.encoders,
            fact_models: snapshot.fact_models,
        })
    }

    pub fn map(
        &self,
        request: EstateDiagnosticsRequest,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstateMapData, EstateDiagnosticsFailure> {
        let (_, snapshot) = self.current(EstateDiagnosticsOperation::Map, request, context)?;
        let mut counts: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
        for memory in public_memories(&snapshot) {
            *counts.entry(memory.wing.clone()).or_default().entry(memory.room.clone()).or_default() += 1;
        }
        let wings = counts.into_iter().map(|(name, rooms)| EstateMapWing {
            name,
            rooms: rooms.into_iter().map(|(name, memory_count)| EstateMapRoom { name, memory_count }).collect(),
        }).collect();
        Ok(EstateMapData { estate_id: canonical_uuid(snapshot.estate_id), wings })
    }

    pub fn ping(
        &self,
        request: EstateDiagnosticsRequest,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstatePingData, EstateDiagnosticsFailure> {
        let (_, snapshot) = self.current(EstateDiagnosticsOperation::Ping, request, context)?;
        if !snapshot.mounted {
            return Err(EstateDiagnosticsFailure::operational(
                "estate_unavailable",
                "The selected estate is not mounted.",
                true,
            ));
        }
        // The LSA retrain backstop is a hardcoded absurd size; an estate that
        // reaches it says so on every ping.
        let backstop = genius_locus_kit::brain::bounded_retraining::LSA_RETRAINING_DOCUMENT_BACKSTOP as u64;
        let lsa_retraining_degraded = snapshot.drawer_rows.filter(|rows| *rows >= backstop).map(|rows| {
            format!("LSA retraining DEGRADED due to size: {rows} drawers reach the {backstop} document backstop; the dense basis no longer retrains")
        });
        Ok(EstatePingData {
            estate_id: canonical_uuid(snapshot.estate_id),
            estate_name: snapshot.estate_name,
            state: "mounted",
            build_serial: context.build_serial.clone(),
            version_skew: if context.version_skew.is_empty() { None } else { Some(context.version_skew.clone()) },
            update_available: context.update_advisory.clone(),
            lsa_retraining_degraded,
        })
    }

    pub fn drain(
        &self,
        request: EstateDiagnosticsRequest,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstateDrainData, EstateDiagnosticsFailure> {
        let (_, snapshot) = self.current(EstateDiagnosticsOperation::Drain, request, context)?;
        Ok(EstateDrainData { drains: snapshot.drains })
    }

    pub fn rebuild(
        &self,
        request: EstateDiagnosticsRequest,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstateRebuildData, EstateDiagnosticsFailure> {
        let (_, snapshot) = self.current(EstateDiagnosticsOperation::Rebuild, request, context)?;
        Ok(EstateRebuildData { state: snapshot.rebuild, matrix: snapshot.matrix,
            last_maintenance: snapshot.last_maintenance, progress: snapshot.rebuild_progress })
    }

    pub fn timing(
        &self,
        request: EstateDiagnosticsRequest,
        context: &EstateDiagnosticsContext,
    ) -> Result<EstateTimingData, EstateDiagnosticsFailure> {
        let (_, snapshot) = self.current(EstateDiagnosticsOperation::Timing, request, context)?;
        Ok(EstateTimingData {
            since_ms: 0,
            watermark_ms: snapshot.timing.watermark_ms,
            truncated: snapshot.timing.truncated,
        })
    }
}
