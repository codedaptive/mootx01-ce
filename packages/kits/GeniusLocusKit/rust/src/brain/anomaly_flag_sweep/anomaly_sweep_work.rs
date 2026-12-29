// brain/anomaly_flag_sweep/anomaly_sweep_work.rs — one sweep batch between
// prepare and settle.

use locus_kit::estate::Estate;
use queuekit::QueueCheckpointStore;

use super::AnomalyContainer;

/// One anomaly sweep batch between `anomaly_sweep_prepare` and
/// `anomaly_sweep_settle`: the containers to score, the estate to score
/// them in, and the checkpoint store the rosters live in. Carries no
/// coordinator borrow, so it can leave the coordinator lock.
pub struct AnomalySweepWork {
    pub estate: Estate,
    pub checkpoints: QueueCheckpointStore,
    pub containers: Vec<AnomalyContainer>,
}
