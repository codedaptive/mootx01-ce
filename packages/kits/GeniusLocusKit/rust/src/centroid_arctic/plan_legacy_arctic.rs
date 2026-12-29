// centroid_arctic/plan_legacy_arctic.rs — plans the legacy Arctic container checkpoint for an Arctic lane.

use std::collections::HashSet;

use queuekit::{CheckpointPrecondition, QueueCheckpointWrite};
use synapsekit::ContainerVectorWrite;

use crate::signal_read::{signal_underlying, SignalReadError};
use super::centroid_resources::CentroidResources;
use super::checkpoint_keys::{centroid_id, centroid_stream};
use super::container_checkpoint::ContainerCheckpoint;
use super::lane_centroid_checkpoint::LaneCentroidCheckpoint;

impl CentroidResources {
    /// Plan the legacy Arctic container checkpoint (keyed by bare node id) for an Arctic lane: its
    /// write joins the fold's checkpoint commit, its vector joins the fold's vector upserts, and the
    /// vector it replaces joins the deletes made after the commit. `publish` false,
    /// or a lane below the privacy floor, removes the checkpoint; a lane of another model, or one
    /// holding no Arctic token, plans nothing. One checkpoint per node per commit.
    pub(super) fn plan_legacy_arctic(&self, state: &LaneCentroidCheckpoint, publish: bool,
        writes: &mut Vec<QueueCheckpointWrite>, keys: &mut HashSet<String>, upserts: &mut Vec<ContainerVectorWrite>,
        stale: &mut Vec<(String, String, i64, String)>) -> Result<(), SignalReadError> {
        if self.arctic_model.as_ref() != Some(&state.model_id) || state.arctic.count == 0 { return Ok(()); }
        let key = centroid_id(&state.node_id);
        if !keys.insert(key.0.clone()) { return Ok(()); }
        let old = self.checkpoints.read(&key, &centroid_stream()).map_err(signal_underlying)?;
        let previous = old.as_ref().and_then(|b| serde_json::from_slice::<ContainerCheckpoint>(b).ok());
        if !publish || !state.accumulator.publishable() {
            if let (Some(old), Some(previous)) = (old, previous) {
                writes.push(QueueCheckpointWrite { id: key, stream: centroid_stream(), precondition: CheckpointPrecondition::Payload(Some(old)), payload: None });
                stale.push((previous.node_id, previous.model_id, previous.span_generation, previous.revision));
            }
            return Ok(());
        }
        let revision = state.arctic_revision();
        let record = ContainerCheckpoint { node_id: state.node_id.clone(), model_id: state.model_id.clone(), span_generation: state.generation,
            revision: revision.clone(), sum: state.accumulator.sum.clone(), span_count: state.accumulator.count,
            distinct_source_count: state.accumulator.source_count() };
        upserts.push(ContainerVectorWrite::Upsert { node_id: state.node_id.clone(), span_model_id: state.model_id.clone(),
            span_generation: state.generation, revision: revision.clone(), model_version: state.model_version.clone(),
            coefficients: state.accumulator.mean() });
        writes.push(QueueCheckpointWrite { id: key, stream: centroid_stream(), precondition: CheckpointPrecondition::Payload(old),
            payload: Some(serde_json::to_vec(&record).map_err(signal_underlying)?) });
        if let Some(previous) = previous {
            if previous.revision != revision || previous.span_generation != state.generation || previous.model_id != state.model_id {
                stale.push((previous.node_id, previous.model_id, previous.span_generation, previous.revision));
            }
        }
        Ok(())
    }
}
