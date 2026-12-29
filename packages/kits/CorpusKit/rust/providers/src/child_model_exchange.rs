use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::protocol::{WorkerRequest, WorkerResponse};
use model_runtime_kit::ModelLoadStatus;

use crate::child_encoder_error_map::child_encoder_error;
use crate::child_encoder_placement::child_encoder_placement;
use crate::model_compute_unit_of::model_compute_unit_of;
use crate::MootAIEncodeChannel;

pub(crate) struct ChildModelExchange {
    directory: PathBuf,
    channel: Arc<dyn MootAIEncodeChannel>,
    status: Mutex<Option<ModelLoadStatus>>,
}

impl ChildModelExchange {
    pub(crate) fn new(directory: PathBuf, channel: Arc<dyn MootAIEncodeChannel>) -> Self {
        Self { directory, channel, status: Mutex::new(None) }
    }

    pub(crate) fn directory(&self) -> &Path {
        &self.directory
    }

    pub(crate) fn placement(&self) -> Option<ComputePlacement> {
        child_encoder_placement(self.status().as_ref())
    }

    pub(crate) fn exchange(&self, model: &str, unit: PlacementUnit,
                           host: fn(&dyn MootAIEncodeChannel, &Path), build: &dyn Fn(u64) -> WorkerRequest)
        -> Result<WorkerResponse, EncoderError> {
        host(self.channel.as_ref(), &self.directory);
        let answer = self.channel.exchange(Some(model), Some(model_compute_unit_of(unit)), None, Duration::ZERO,
                                           false, build, &AtomicBool::new(false));
        let mut status = self.status();
        match answer {
            Ok((response, _)) => {
                *status = response.load_state.iter().flatten().find(|status| status.model == model).cloned();
                Ok(response)
            }
            Err(failure) => {
                *status = None;
                Err(child_encoder_error(model, failure))
            }
        }
    }

    fn status(&self) -> MutexGuard<'_, Option<ModelLoadStatus>> {
        self.status.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
